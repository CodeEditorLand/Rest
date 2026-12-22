//! # Fact::Consts: the all-caps string constants the source declares
//!
//! ## Contract
//!
//! - `From(&Program) -> Vec<(String, String)>`: every `const NAME = 'literal'`
//!   declarator whose name is all-caps (`A-Z`, `0-9`, `_`) or shaped (`ipc*`,
//!   `*Channel`, `*ChannelName`, `*Id`) and whose initializer is a string
//!   literal (or a `TSAs` string literal), as `(NAME, value)` pairs in
//!   declaration order.
//! - `Scan(&[(&Path, &str)]) -> BBTreeMap<String, String>`: builds the
//!   cross-file constant table over candidate files' already-read text, parsing
//!   only text that mentions `const ` and a quoted string; a later file wins on
//!   the same key.
//! - Refuses a non-string initializer or an unshaped name by skipping it
//!   (mechanism: `match`/`continue`).
//! - Refuses an unparseable file in `Scan` by contributing nothing.
//!
//! ## Limits
//!
//! - Only shaped names are collected: a camelCase string constant shared across
//!   files that is neither all-caps nor channel-shaped is not in the table (a
//!   generic name like `ID` would collide across files).
//! - No constant evaluation (template literals, concatenation, imports).
//! - A file that qualifies is parsed here and again by `Collect::Fn` (the same
//!   barrier as `Fact::Enums`).
//!
//! Cohesive mechanism: `Collector`, `From` and `Scan` are one constant visitor -
//! `From` reads one program through the visitor and `Scan` builds the
//! cross-file table from it.
//!
//! Because: channel ids and other keys are often declared as an exported
//! `const FOO_CHANNEL_NAME = 'foo'` in one module and used as a bare
//! identifier in another; the per-file matcher cannot resolve an imported
//! constant on its own.

use oxc_ast::ast::{BindingPattern, Expression, Program, VariableDeclarator};
use oxc_ast_visit::{Visit, walk};

/// Collects `(NAME, value)` pairs from one parsed program.
struct Collector {
	Out:Vec<(String, String)>,
}

impl<'a> Visit<'a> for Collector {
	fn visit_variable_declarator(&mut self, It:&VariableDeclarator<'a>) {
		let BindingPattern::BindingIdentifier(Ident) = &It.id else {
			walk::walk_variable_declarator(self, It);

			return;
		};

		let Name = Ident.name.as_str();

		let Caps = !Name.is_empty()
			&& Name.chars().all(|Each| {
				Each.is_ascii_uppercase()
					|| Each.is_ascii_digit()
					|| Each == '_'
			});

		let Shaped = Caps
			|| Name.starts_with("ipc")
			|| Name.ends_with("Channel")
			|| Name.ends_with("ChannelName")
			|| Name.ends_with("Id");

		if Shaped {
			let Value = match &It.init {
				Some(Expression::StringLiteral(Lit)) => {
					Lit.value.as_str().map(str::to_string)
				},

				Some(Expression::TSAsExpression(As)) => {
					match &As.expression {
						Expression::StringLiteral(Lit) => {
							Lit.value.as_str().map(str::to_string)
						},

						_ => None,
					}
				},

				_ => None,
			};

			if let Some(Value) = Value {
				self.Out.push((Name.to_string(), Value));
			}
		}

		walk::walk_variable_declarator(self, It);
	}
}

/// Collect the all-caps string constants of one parsed program as
/// `(NAME, value)` pairs, in declaration order.
pub fn From<'a>(Program:&Program<'a>) -> Vec<(String, String)> {
	let mut Collector = Collector { Out:Vec::new() };

	Collector.visit_program(Program);

	Collector.Out
}

/// Build the constant table over the candidate files' already-read text:
/// parses only text that mentions `const ` and a quoted string, and merges
/// every `NAME -> value` pair (a later file wins on the same key).
pub fn Scan(
	Sources:&[(&std::path::Path, &str)],
) -> bbtree::unsync::BBTreeMap<String, String> {
	let mut Out:bbtree::unsync::BBTreeMap<String, String> =
		bbtree::unsync::BBTreeMap::new();

	for &(Path, Text) in Sources {
		if !Text.contains("const ")
			|| (!Text.contains("'") && !Text.contains("\""))
		{
			continue;
		}

		let Allocator = oxc_allocator::Allocator::default();

		let Parsed = oxc_parser::Parser::new(
			&Allocator,
			Text,
			crate::Classify::SourceType::Fn(&Path.to_string_lossy()),
		)
		.parse();

		if !Parsed.diagnostics.is_empty() {
			continue;
		}

		for (Key, Value) in From(&Parsed.program) {
			Out.insert(Key, Value);
		}
	}

	Out
}
