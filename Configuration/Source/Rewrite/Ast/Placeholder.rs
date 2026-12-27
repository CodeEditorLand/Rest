//! # Rewrite::Ast::Placeholder: substitute template placeholders in AST nodes
//!
//! ## Contract
//!
//! - `Fn(Text, Values) -> String`: parses `Text` as a CommonJS TypeScript
//!   fragment through `Syntactic::TypeScript::Rewrite::Fn::Fn`, finds every
//!   identifier, string/template/regex literal and comment that carries one of
//!   the placeholder tokens, and replaces the token with the supplied value
//!   through `Syntactic::TypeScript::Rewrite::Edits` (validated `Text::Patch`
//!   span edits).
//! - String values are escaped for the literal's quote; regex values are
//!   escaped for a regex pattern; identifier values are spliced as expression
//!   text. Comments are replaced raw, matching the historical template
//!   renderer.
//! - Refuses a parse failure by returning `Text` unchanged, so the caller sees
//!   the unresolved placeholders rather than a mangled fragment.
//!
//! ## Limits
//!
//! - Replacements are simultaneous over the original spans; a value that itself
//!   contains another placeholder token is not expanded again.
//! - Not a source rewriter for arbitrary user code: `Values` is the template's
//!   substitution table.

/// Substitute placeholder tokens in the AST nodes and comments of `Text`.
pub(crate) fn Fn(Text:&str, Values:&[(&str, &str)]) -> String {
	let Result = Syntactic::TypeScript::Rewrite::Fn::Fn(
		Text,
		"template.cts",
		|Program, Edits| {
			let mut Collector = Collector {
				Text,
				Values,
				Edits,
				Error:None,
				Seen:Vec::new(),
				Header_Start:0,
			};

			Collector.visit_program(Program);

			match Collector.Error {
				Some(Error) => Err(Error),

				None => Ok(()),
			}
		},
	);

	Result.unwrap_or_else(|_| Text.to_string())
}

/// Substitute placeholder tokens and drop the leading comment header in one
/// OXC parse, instead of parsing once to find the header and again to
/// substitute.
pub(crate) fn Fn_Without_Header(Text:&str, Values:&[(&str, &str)]) -> String {
	let mut Header:Option<usize> = None;

	let Result = Syntactic::TypeScript::Rewrite::Fn::Fn(
		Text,
		"template.cts",
		|Program, Edits| {
			let Start = Header_Start(Program);

			Header = Start;

			let Some(Start) = Start else {
				return Ok(());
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

	match Result {
		Ok(Next) => {
			match Header {
				Some(Start) => Next.get(Start..).unwrap_or(&Next).to_string(),

				None => String::new(),
			}
		},

		Err(_) => Text.trim_start().to_string(),
	}
}

/// The byte offset of the first real token: hashbang, directive or statement.
fn Header_Start(Program:&oxc_ast::ast::Program) -> Option<usize> {
	if let Some(Each) = Program.hashbang.as_ref() {
		Some(Each.span.start as usize)
	} else if let Some(Each) = Program.directives.first() {
		Some(Each.span.start as usize)
	} else if let Some(Each) = Program.body.first() {
		Some(Each.span().start as usize)
	} else {
		None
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

		if let Err(Error) =
			self.Edits.Replace(oxc_span::Span::new(From, To), Replacement)
		{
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
				Next = Next.replace(Token, &Escape_String(Value, '`'));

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
	fn visit_program(&mut self, It:&oxc_ast::ast::Program<'ast>) {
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

		It:&oxc_ast::ast::IdentifierReference<'ast>,
	) {
		let Span = It.span;

		self.Identifier(It.name.as_str(), Span.start, Span.end);

		walk::walk_identifier_reference(self, It);
	}

	fn visit_identifier_name(
		&mut self,
		It:&oxc_ast::ast::IdentifierName<'ast>,
	) {
		let Span = It.span;

		self.Identifier(It.name.as_str(), Span.start, Span.end);

		walk::walk_identifier_name(self, It);
	}

	fn visit_binding_identifier(
		&mut self,

		It:&oxc_ast::ast::BindingIdentifier<'ast>,
	) {
		let Span = It.span;

		self.Identifier(It.name.as_str(), Span.start, Span.end);

		walk::walk_binding_identifier(self, It);
	}

	fn visit_string_literal(&mut self, It:&oxc_ast::ast::StringLiteral<'ast>) {
		let Span = It.span;

		self.Literal(Span.start, Span.end, Literal::String);
	}

	fn visit_template_element(
		&mut self,

		It:&oxc_ast::ast::TemplateElement<'ast>,
	) {
		let Span = It.span;

		self.Template_Element(Span.start, Span.end);
	}

	fn visit_reg_exp_literal(&mut self, It:&oxc_ast::ast::RegExpLiteral<'ast>) {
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
			Next = Next.replace(Token, &Escape_String(Value, Quote));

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
			Next = Next.replace(Token, &Escape_Regex(Value));

			Changed = true;
		}
	}

	Changed.then(|| format!("/{Next}/{Flags}"))
}

fn Escape_String(Value:&str, Quote:char) -> String {
	if Quote == '"' || Quote == '\'' {
		let Literal = Syntactic::TypeScript::Emit::String::Quote::Fn(
			Value,
			Quote == '\'',
		);

		return Literal
			.get(1..Literal.len().saturating_sub(1))
			.unwrap_or(&Literal)
			.to_string();
	}

	let mut Out = String::with_capacity(Value.len());

	for Character in Value.chars() {
		match Character {
			'\\' => Out.push_str("\\\\"),

			'\n' => Out.push_str("\\n"),

			'\r' => Out.push_str("\\r"),

			'\t' => Out.push_str("\\t"),

			'\u{2028}' => Out.push_str("\\u2028"),

			'\u{2029}' => Out.push_str("\\u2029"),

			'$' => Out.push_str("\\$"),

			Each if Each == Quote => {
				Out.push('\\');

				Out.push(Each);
			},

			Each => Out.push(Each),
		}
	}

	Out
}

fn Escape_Regex(Value:&str) -> String {
	let mut Out = String::with_capacity(Value.len());

	for Character in Value.chars() {
		match Character {
			'\\' | '^' | '$' | '.' | '|' | '?' | '*' | '+' | '(' | ')'
			| '[' | ']' | '{' | '}' | '/' => {
				Out.push('\\');

				Out.push(Character);
			},

			Each => Out.push(Each),
		}
	}

	Out
}

use oxc_ast_visit::{Visit, walk};
use oxc_span::GetSpan;
use Syntactic::TypeScript::Rewrite::{
	Edits::Struct as Rewrite_Edits,
	Fault::Enum as Fault,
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
}
