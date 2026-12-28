//! # Rewrite::Ast::Placeholder: substitute template placeholders in AST nodes
//!
//! ## Contract
//!
//! - `Fn(Text, Values) -> String`: parses `Text` as a CommonJS TypeScript
//!   fragment through `Syntactic::TypeScript::Rewrite::Fn::Fn`; on a parse
//!   failure it retries with the module TypeScript source type so fragments
//!   with top-level `await` or `import.meta` substitute too. It finds every
//!   identifier, string/template/regex literal and comment that carries one of
//!   the placeholder tokens, and replaces the token with the supplied value
//!   through `Syntactic::TypeScript::Rewrite::Edits` (validated `Text::Patch`
//!   span edits).
//! - `Fn_Without_Header` does the same and drops the leading comment header in
//!   the same parse while keeping any leading legal comment (`/*! ... */`),
//!   such as a generated loader's marker line.
//! - String values are escaped for the literal's quote through
//!   `Syntactic::TypeScript::Emit::String::Quote`; template quasi values
//!   through `Syntactic::TypeScript::Emit::Template`; regex values through
//!   `Syntactic::TypeScript::Emit::Regex`; identifier values are spliced as
//!   expression text. Comments are replaced raw, matching the historical
//!   template renderer.
//! - Refuses a parse failure by returning `Text` unchanged, so the caller sees
//!   the unresolved placeholders rather than a mangled fragment.
//!
//! ## Limits
//!
//! - CommonJS TypeScript is tried first so a fragment with a top-level `return`
//!   keeps parsing; the module retry runs only when that parse fails.
//! - Replacements are simultaneous over the original spans; a value that itself
//!   contains another placeholder token is not expanded again.
//! - Not a source rewriter for arbitrary user code: `Values` is the template's
//!   substitution table.

/// Substitute placeholder tokens in the AST nodes and comments of `Text`.
pub(crate) fn Fn(Text:&str, Values:&[(&str, &str)]) -> String {

	match Substitute(Text, Values, false) {
		Ok((Next, _)) => Next,

		Err(_) => Text.to_string(),
	}
}

/// Substitute placeholder tokens and drop the leading comment header in one
/// OXC parse, instead of parsing once to find the header and again to
/// substitute.
pub(crate) fn Fn_Without_Header(Text:&str, Values:&[(&str, &str)]) -> String {

	match Substitute(Text, Values, true) {
		Ok((Next, Header)) => {
			match Header {
				Some(Start) => Next.get(Start..).unwrap_or(&Next).to_string(),

				None => String::new(),
			}
		},

		Err(_) => Text.trim_start().to_string(),
	}
}

/// Substitute through a CommonJS parse first, then through a module parse when
/// the CommonJS source type rejects the fragment (top-level `await`,
/// `import.meta`).
fn Substitute(
	Text:&str,

	Values:&[(&str, &str)],

	Strip_Header:bool,
) -> Result<(String, Option<usize>), Fault> {

	match Render(Text, Values, "template.cts", Strip_Header) {
		Err(Fault::Parse(_)) => {
			Render(Text, Values, "template.mts", Strip_Header)
		},

		Other => Other,
	}
}

/// Run one placeholder pass with `FilePath`'s TypeScript source type.
fn Render(
	Text:&str,

	Values:&[(&str, &str)],

	FilePath:&str,

	Strip_Header:bool,
) -> Result<(String, Option<usize>), Fault> {

	let mut Header:Option<usize> = None;

	let Result = Syntactic::TypeScript::Rewrite::Fn::Fn(
		Text,

		FilePath,

		|Program, Edits| {
			let Start = match Strip_Header {
				true => {
					let Start = Header_Start(Program);

					Header = Start;

					let Some(Start) = Start else {
						return Ok(());
					};

					Start
				},

				false => 0,
			};

			let mut Collector = Collector {
				Text,
				Values,
				Edits,
				Error:None,
				Seen:Vec::new(),
				Header_Start:Start,
			};

			Collector.visit_program(Program);

			match Collector.Error {
				Some(Error) => Err(Error),

				None => Ok(()),
			}
		},
	);

	Result.map(|Next| (Next, Header))
}

/// The byte offset where rendered output starts: the earliest leading legal
/// comment, hashbang, directive or statement.
fn Header_Start(
	Program:&Syntactic::TypeScript::Oxc::Ast::ast::Program,
) -> Option<usize> {

	let First = if let Some(Each) = Program.hashbang.as_ref() {
		Some(Each.span.start as usize)
	} else if let Some(Each) = Program.directives.first() {
		Some(Each.span.start as usize)
	} else if let Some(Each) = Program.body.first() {
		Some(Each.span().start as usize)
	} else {
		None
	};

	let Legal = Program
		.comments
		.iter()
		.filter(|Each| Each.is_legal())
		.map(|Each| Each.span.start as usize)
		.filter(|Start| First.map_or(true, |End| *Start < End))
		.min();

	match (Legal, First) {
		(Some(Legal), Some(First)) => Some(Legal.min(First)),

		(Some(Legal), None) => Some(Legal),

		(None, First) => First,
	}
}

struct Collector<'t, 'v, 'e> {

	Text:&'t str,

	Values:&'v [(&'v str, &'v str)],

	Edits:&'e mut Rewrite_Edits<'t>,

	Error:Option<Fault>,

	Seen:Vec<(usize, usize)>,

	Header_Start:usize,
}

impl<'t, 'v, 'e> Collector<'t, 'v, 'e> {

	fn Push(&mut self, Start:usize, End:usize, Replacement:String) {
		// An unaliased `export { X }` (and `import { X }`) gives `local` and
		// `exported` the same span. The OXC visitor reaches both names, so the
		// same span is offered twice with the same replacement; keep one edit
		// rather than letting `Patch` refuse the whole set as overlapping.
		if self.Seen.iter().any(|(From, To)| *From == Start && *To == End) {
			return;
		}

		self.Seen.push((Start, End));

		let (Ok(From), Ok(To)) = (u32::try_from(Start), u32::try_from(End))

		else {
			return;
		};

		if let Err(Error) = self.Edits.Replace(
			Syntactic::TypeScript::Oxc::Span::new(From, To),

			Replacement,
		) {
			self.Error.get_or_insert(Error);
		}
	}

	fn Lookup(&self, Name:&str) -> Option<&'v str> {
		self.Values
			.iter()
			.find(|(Token, _)| *Token == Name)
			.map(|(_, Value)| *Value)
	}

	fn Identifier(&mut self, Name:&str, Start:u32, End:u32) {
		if let Some(Value) = self.Lookup(Name) {
			self.Push(Start as usize, End as usize, Value.to_string());
		}
	}

	fn Literal(&mut self, Start:u32, End:u32, Kind:Literal) {
		let (Start, End) = (Start as usize, End as usize);

		let Some(Raw) = self.Text.get(Start..End) else {
			return;
		};

		let Next = match Kind {
			Literal::String => Replace_String(Raw, self.Values),

			Literal::Regex => Replace_Regex(Raw, self.Values),
		};

		if let Some(Next) = Next {
			self.Push(Start, End, Next);
		}
	}

	fn Template_Element(&mut self, Start:u32, End:u32) {
		let (Start, End) = (Start as usize, End as usize);

		let Some(Raw) = self.Text.get(Start..End) else {
			return;
		};

		let mut Next = Raw.to_string();

		let mut Changed = false;

		for (Token, Value) in self.Values {
			if Next.contains(Token) {
				Next = Next.replace(
					Token,

					&Syntactic::TypeScript::Emit::Template::Fn(Value),
				);

				Changed = true;
			}
		}

		if Changed {
			self.Push(Start, End, Next);
		}
	}

	fn Comment(&mut self, Start:u32, End:u32) {
		let (Start, End) = (Start as usize, End as usize);

		let Some(Raw) = self.Text.get(Start..End) else {
			return;
		};

		let mut Next = Raw.to_string();

		let mut Changed = false;

		for (Token, Value) in self.Values {
			if Next.contains(Token) {
				Next = Next.replace(Token, Value);

				Changed = true;
			}
		}

		if Changed {
			self.Push(Start, End, Next);
		}
	}
}

enum Literal {

	String,

	Regex,
}

impl<'ast, 't, 'v, 'e> Visit<'ast> for Collector<'t, 'v, 'e> {

	fn visit_program(
		&mut self,

		It:&Syntactic::TypeScript::Oxc::Ast::ast::Program<'ast>,
	) {
		for Each in &It.comments {
			let Span = Each.span;

			if Span.start as usize >= self.Header_Start {
				self.Comment(Span.start, Span.end);
			}
		}

		walk::walk_program(self, It);
	}

	fn visit_identifier_reference(
		&mut self,

		It:&Syntactic::TypeScript::Oxc::Ast::ast::IdentifierReference<'ast>,
	) {
		let Span = It.span;

		self.Identifier(It.name.as_str(), Span.start, Span.end);

		walk::walk_identifier_reference(self, It);
	}

	fn visit_identifier_name(
		&mut self,

		It:&Syntactic::TypeScript::Oxc::Ast::ast::IdentifierName<'ast>,
	) {
		let Span = It.span;

		self.Identifier(It.name.as_str(), Span.start, Span.end);

		walk::walk_identifier_name(self, It);
	}

	fn visit_binding_identifier(
		&mut self,

		It:&Syntactic::TypeScript::Oxc::Ast::ast::BindingIdentifier<'ast>,
	) {
		let Span = It.span;

		self.Identifier(It.name.as_str(), Span.start, Span.end);

		walk::walk_binding_identifier(self, It);
	}

	fn visit_string_literal(
		&mut self,

		It:&Syntactic::TypeScript::Oxc::Ast::ast::StringLiteral<'ast>,
	) {
		let Span = It.span;

		self.Literal(Span.start, Span.end, Literal::String);
	}

	fn visit_template_element(
		&mut self,

		It:&Syntactic::TypeScript::Oxc::Ast::ast::TemplateElement<'ast>,
	) {
		let Span = It.span;

		self.Template_Element(Span.start, Span.end);
	}

	fn visit_reg_exp_literal(
		&mut self,

		It:&Syntactic::TypeScript::Oxc::Ast::ast::RegExpLiteral<'ast>,
	) {
		let Span = It.span;

		self.Literal(Span.start, Span.end, Literal::Regex);
	}
}

fn Replace_String(Raw:&str, Values:&[(&str, &str)]) -> Option<String> {

	let Quote = Raw.chars().next()?;

	if Quote != '"' && Quote != '\'' {
		return None;
	}

	if Raw.len() < 2 || !Raw.ends_with(Quote) {
		return None;
	}

	let Inner = &Raw[1..Raw.len() - 1];

	let mut Next = Inner.to_string();

	let mut Changed = false;

	for (Token, Value) in Values {
		if Next.contains(Token) {
			let Literal = Syntactic::TypeScript::Emit::String::Quote::Fn(
				Value,

				Quote == '\'',
			);

			let Escaped = Literal
				.get(1..Literal.len().saturating_sub(1))
				.unwrap_or(&Literal);

			Next = Next.replace(Token, Escaped);

			Changed = true;
		}
	}

	Changed.then(|| format!("{Quote}{Next}{Quote}"))
}

fn Replace_Regex(Raw:&str, Values:&[(&str, &str)]) -> Option<String> {

	if !Raw.starts_with('/') {
		return None;
	}

	let Last = Raw.rfind('/')?;

	if Last == 0 {
		return None;
	}

	let Pattern = &Raw[1..Last];

	let Flags = &Raw[Last + 1..];

	let mut Next = Pattern.to_string();

	let mut Changed = false;

	for (Token, Value) in Values {
		if Next.contains(Token) {
			Next = Next
				.replace(Token, &Syntactic::TypeScript::Emit::Regex::Fn(Value));

			Changed = true;
		}
	}

	Changed.then(|| format!("/{Next}/{Flags}"))
}

use Syntactic::TypeScript::{
	Oxc::GetSpan,
	Rewrite::{Edits::Struct as Rewrite_Edits, Fault::Enum as Fault},
	Traverse::{Visit, walk},
};

#[cfg(test)]
mod tests {
	use super::{Fn, Fn_Without_Header};

	#[test]
	fn without_header_drops_leading_comments_and_substitutes_the_body() {
		let Out = Fn_Without_Header(
			"// @ts-nocheck\n/* __LAND_NAME__ */\nconst a = __LAND_NAME__; /* __LAND_NAME__ */\n",

			&[("__LAND_NAME__", "Land")],
		);

		assert_eq!(Out, "const a = Land; /* Land */\n");
	}

	#[test]
	fn without_header_keeps_a_leading_legal_marker_and_substitutes_the_body() {
		let Out = Fn_Without_Header(
			"/*! Sequential dynamic import loader */\nconst Imports = __LAND_IMPORTS__;\n",

			&[("__LAND_IMPORTS__", "[\"./a.js\"]")],
		);

		assert_eq!(
			Out,

			"/*! Sequential dynamic import loader */\nconst Imports = [\"./a.js\"];\n"
		);
	}

	#[test]
	fn substitutes_unaliased_reexport_names_and_specifier() {
		let Out = Fn(
			"export { __LAND_ORIGINAL__ } from \"__LAND_SPECIFIER__\";",

			&[
				("__LAND_ORIGINAL__", "registerSingleton"),

				("__LAND_SPECIFIER__", "./extensions.js"),
			],
		);

		assert_eq!(
			Out,

			"export { registerSingleton } from \"./extensions.js\";"
		);
	}

	#[test]
	fn substitutes_aliased_and_default_reexports() {
		let Alias = Fn(
			"export { __LAND_REPLACEMENT__ as __LAND_ORIGINAL__ } from \"__LAND_SPECIFIER__\";",

			&[
				("__LAND_REPLACEMENT__", "NewName"),

				("__LAND_ORIGINAL__", "OldName"),

				("__LAND_SPECIFIER__", "./provider.js"),
			],
		);

		assert_eq!(
			Alias,

			"export { NewName as OldName } from \"./provider.js\";"
		);

		let Default = Fn(
			"export { default } from \"__LAND_SPECIFIER__\";",

			&[("__LAND_SPECIFIER__", "./provider.js")],
		);

		assert_eq!(Default, "export { default } from \"./provider.js\";");
	}

	#[test]
	fn substitutes_every_occurrence_in_literals_and_comments() {
		let Out = Fn(
			"/* __LAND_NAME__ */\nconst a = \"__LAND_NAME__-__LAND_NAME__\";\nconst b = __LAND_NAME__ + __LAND_NAME__;\n",

			&[("__LAND_NAME__", "Land")],
		);

		assert_eq!(
			Out,

			"/* Land */\nconst a = \"Land-Land\";\nconst b = Land + Land;\n"
		);
	}

	#[test]
	fn substitutes_template_literal_quasis_with_expressions() {
		let Out = Fn(
			"const a = `pre __LAND_X__ ${value} post __LAND_X__`;",

			&[("__LAND_X__", "A${B}")],
		);

		assert_eq!(Out, "const a = `pre A\\${B} ${value} post A\\${B}`;");
	}

	#[test]
	fn substitutes_regex_pattern_tokens() {
		let Out = Fn(
			"const r = /__LAND_SCHEME__\\/__LAND_PATH__/g;",

			&[
				("__LAND_SCHEME__", "vscode-file://vscode-app/"),

				("__LAND_PATH__", "Static/Application/"),
			],
		);

		assert_eq!(
			Out,

			"const r = /vscode-file:\\/\\/vscode-app\\/\\/Static\\/Application\\//g;"
		);
	}

	#[test]
	fn substitutes_top_level_await_in_a_module_fragment() {
		let Out = Fn(
			"await __LAND_ANCHOR__;\n",

			&[("__LAND_ANCHOR__", "result.main(configuration)")],
		);

		assert_eq!(Out, "await result.main(configuration);\n");
	}

	#[test]
	fn substitutes_import_meta_and_top_level_await_in_a_module_fragment() {
		let Out = Fn_Without_Header(
			"// @ts-nocheck\nconst Imports = __LAND_IMPORTS__;\nconst Target = new URL(\"__LAND_PATH__\", import.meta.url);\nawait import(Imports[0]);\n",

			&[
				("__LAND_IMPORTS__", "[\"./a.js\"]"),

				("__LAND_PATH__", "./a.js"),
			],
		);

		assert_eq!(
			Out,

			"const Imports = [\"./a.js\"];\nconst Target = new URL(\"./a.js\", import.meta.url);\nawait import(Imports[0]);\n"
		);
	}

	#[test]
	fn keeps_top_level_return_in_a_commonjs_fragment() {
		let Out = Fn(
			"return __LAND_ANCHOR__;\n",

			&[("__LAND_ANCHOR__", "result.main(configuration)")],
		);

		assert_eq!(Out, "return result.main(configuration);\n");
	}

	#[test]
	fn returns_the_text_unchanged_when_both_parses_fail() {
		let Text = "const = __LAND_NAME__;\n";

		assert_eq!(Fn(Text, &[("__LAND_NAME__", "Land")]), Text);
	}
}
