//! # NLS::Extract: read the keys a source declares
//!
//! ## What this is
//!
//! The extraction of localization keys: `localize('key', 'value')` and
//! `localize2('key', 'value', 'detail')`, with or without the `nls.` receiver.
//!
//! ## Why it exists
//!
//! Extraction runs before compilation and must not fail on source that does not
//! compile yet - a key-to-default map is all the bundle needs, and it can be
//! read from the syntax tree without type information.
//!
//! ## What it refuses
//!
//! - A key built at run time: only a string literal is a key.
//! - A duplicate key with a second value: the first default wins, so the map is
//!   stable across a reordered source.
//! - **Pattern matching as a substitute for parsing.** This module used two
//!   regular expressions over the source text. That is an antipattern: a regex
//!   matches the characters `localize(` inside a comment or a string, cannot
//!   tell which argument is the key once a call is reformatted or gains an
//!   argument, and silently returns an empty map when the shape shifts. The
//!   syntax tree has none of those failure modes - a call is a call, an
//!   argument is an argument.
//!
//! ## Schema index
//!
//! `Extract` declares the operation and its one relation, the key map.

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
