//! # Rewrite::Ast::Placeholder: substitute template placeholders in AST nodes
//!
//! ## Contract
//!
//! - `Fn(Text, Values) -> String`: parses `Text` as a CommonJS TypeScript
//!   fragment, finds every identifier, string/template/regex literal and
//!   comment that carries one of the placeholder tokens, and replaces the token
//!   with the supplied value through validated `Patch` edits.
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
	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		Text,
		SourceType::ts().with_commonjs(true),
	);

	if Parsed.diagnostics.has_errors() {
		return Text.to_string();
	}

	let mut Collector = Collector { Text, Values, Edits:Vec::new() };

	Collector.visit_program(&Parsed.program);

	match Patch::Fn::Fn(Text, &Collector.Edits) {
		Ok(Each) => Each,

		Err(_) => Text.to_string(),
	}
}

struct Collector<'a> {
	Text:&'a str,

	Values:&'a [(&'a str, &'a str)],

	Edits:Vec<Patch::Edit::Struct>,
}

impl<'a> Collector<'a> {
	fn Push(&mut self, Start:usize, End:usize, Replacement:String) {
		if let Some(Expected) = self.Text.get(Start..End) {
			self.Edits.push(Patch::Edit::Struct {
				End,

				Expected:Expected.to_string(),

				Replacement,

				Start,
			});
		}
	}

	fn Lookup(&self, Name:&str) -> Option<&'a str> {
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

			Literal::Template => Replace_Template(Raw, self.Values),

			Literal::Regex => Replace_Regex(Raw, self.Values),
		};

		if let Some(Next) = Next {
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

	Template,

	Regex,
}

impl<'a, 'b> Visit<'a> for Collector<'b> {
	fn visit_program(&mut self, It:&oxc_ast::ast::Program<'a>) {
		for Each in &It.comments {
			let Span = Each.span;

			self.Comment(Span.start, Span.end);
		}

		walk::walk_program(self, It);
	}

	fn visit_identifier_reference(
		&mut self,
		It:&oxc_ast::ast::IdentifierReference<'a>,
	) {
		let Span = It.span;

		self.Identifier(It.name.as_str(), Span.start, Span.end);

		walk::walk_identifier_reference(self, It);
	}

	fn visit_identifier_name(&mut self, It:&oxc_ast::ast::IdentifierName<'a>) {
		let Span = It.span;

		self.Identifier(It.name.as_str(), Span.start, Span.end);

		walk::walk_identifier_name(self, It);
	}

	fn visit_binding_identifier(
		&mut self,
		It:&oxc_ast::ast::BindingIdentifier<'a>,
	) {
		let Span = It.span;

		self.Identifier(It.name.as_str(), Span.start, Span.end);

		walk::walk_binding_identifier(self, It);
	}

	fn visit_string_literal(&mut self, It:&oxc_ast::ast::StringLiteral<'a>) {
		let Span = It.span;

		self.Literal(Span.start, Span.end, Literal::String);
	}

	fn visit_template_literal(
		&mut self,
		It:&oxc_ast::ast::TemplateLiteral<'a>,
	) {
		if It.expressions.is_empty() {
			let Span = It.span;

			self.Literal(Span.start, Span.end, Literal::Template);
		} else {
			walk::walk_template_literal(self, It);
		}
	}

	fn visit_reg_exp_literal(&mut self, It:&oxc_ast::ast::RegExpLiteral<'a>) {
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

fn Replace_Template(Raw:&str, Values:&[(&str, &str)]) -> Option<String> {
	if Raw.len() < 2 || !Raw.starts_with('`') || !Raw.ends_with('`') {
		return None;
	}

	let Inner = &Raw[1..Raw.len() - 1];

	let mut Next = Inner.to_string();

	let mut Changed = false;

	for (Token, Value) in Values {
		if Next.contains(Token) {
			Next = Next.replace(Token, &Escape_String(Value, '`'));

			Changed = true;
		}
	}

	Changed.then(|| format!("`{Next}`"))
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

use oxc_allocator::Allocator;
use oxc_ast_visit::{Visit, walk};
use oxc_span::{GetSpan, SourceType};

use crate::Patch;
