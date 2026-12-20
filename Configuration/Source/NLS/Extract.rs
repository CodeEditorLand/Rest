//! # NLS::Extract: read the keys a source declares
//!
//! ## Contract
//!
//! - `Fn(Source: &str) -> BBTreeMap<String, String>`: parses `<Source>` as
//!   TypeScript and collects every `localize`/`localize2` call's first two
//!   string-literal arguments into a key-to-default map; a call may use a bare
//!   identifier or the `nls.` receiver.
//! - `MUST` keep the first default for a duplicate key (mechanism:
//!   `entry(...).or_insert(...)`).
//! - Refuses a key or value that is not a string literal: the call is ignored
//!   (mechanism: `match` on `Argument::StringLiteral`).
//! - Refuses a receiver other than bare `localize`/`localize2` or `nls.<those>`
//!   (mechanism: `Callee` match returning `None`).
//!
//! ## Limits
//!
//! - Does not type-check or require `<Source>` to compile; it parses with
//!   `SourceType::ts()` and ignores parse diagnostics.
//! - Does not resolve keys built at run time or calls whose first or second
//!   argument is not a string literal.
//!
//! Implementation detail: `Keys`, `Callee` and `Literal` are private helpers
//! used only by `Fn`.
//!
//! Because: extraction runs before compilation and needs only the syntax tree,
//! not type information.

use bbtree::unsync::BBTreeMap;

use oxc_allocator::Allocator;

use oxc_ast::ast::{Argument, CallExpression, Expression};

use oxc_ast_visit::{Visit, walk};

use oxc_parser::Parser;

use oxc_span::SourceType;

/// Extract every localization key and its default value.
pub fn Fn(Source:&str) -> BBTreeMap<String, String> {

	let Allocator = Allocator::default();

	let Parsed = Parser::new(&Allocator, Source, SourceType::ts()).parse();

	let mut Collector = Keys { Entries:BBTreeMap::new() };

	Collector.visit_program(&Parsed.program);

	Collector.Entries
}

/// Collects `localize` / `localize2` calls from anywhere in a module.
struct Keys {

	Entries:BBTreeMap<String, String>,
}

impl<'a> Visit<'a> for Keys {

	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		match Callee(&It.callee) {
			Some(Name) => {
				if Name == "localize" || Name == "localize2" {
					let Key = It.arguments.first().and_then(Literal);

					let Value = It.arguments.get(1).and_then(Literal);

					match (Key, Value) {
						(Some(Key), Some(Value)) => {
							self.Entries.entry(Key).or_insert(Value);
						},

						_ => {},
					}
				}
			},

			None => {},
		}

		walk::walk_call_expression(self, It);
	}
}

/// The called name, when it is `localize`, `localize2` or `nls.<those>`.
fn Callee(Callee:&Expression) -> Option<String> {

	match Callee {
		Expression::Identifier(Each) => Some(Each.name.as_str().to_string()),

		// `nls.localize(...)`: only the receiver named `nls` counts, so an
		// unrelated object that happens to have a `localize` method is not
		// mistaken for the localization API.
		Expression::StaticMemberExpression(Each) => {
			let Object = match &Each.object {
				Expression::Identifier(Each) => Each.name.as_str(),

				_ => return None,
			};

			match Object == "nls" {
				true => Some(Each.property.name.as_str().to_string()),

				false => None,
			}
		},

		_ => None,
	}
}

/// The value of a string-literal argument.
fn Literal(Argument:&Argument) -> Option<String> {

	match Argument {
		Argument::StringLiteral(Each) => {
			Each.value.as_str().map(|Each| Each.to_string())
		},

		_ => None,
	}
}
