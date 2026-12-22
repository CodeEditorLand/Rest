//! # NLS::Extract: read the keys a source declares
//!
//! ## Contract
//!
//! - `Fn(Source: &str) -> BBTreeMap<String, String>`: parses `<Source>` as
//!   TypeScript and collects every `localize`/`localize2` call's key and default
//!   message into a key-to-default map; a call may use a bare identifier or the
//!   `nls.` receiver. The key is a string literal or an object literal with a
//!   string-literal `key` property (the `{ key, comment }` form the compiler
//!   emits); the message is the second argument's string literal.
//! - `Messages(Source: &str) -> Vec<String>`: parses `<Source>` as an
//!   unambiguous JavaScript module and returns every `localize`/`localize2`
//!   default message in source order, including repeated messages, so the
//!   server build can emit the message array VS Code's loader expects.
//! - `Tree(Root: &Path) -> Vec<String>`: walks `<Root>` in sorted path order,
//!   reads every `.js`/`.mjs`/`.cjs` module and every `.ts`/`.mts`/`.cts`/
//!   `.tsx`/`.jsx` source (never the generated `nls.messages.*` or a `.d.ts`
//!   declaration), and concatenates the messages over them.
//! - `MUST` keep the first default for a duplicate key (mechanism:
//!   `entry(...).or_insert(...)`).
//! - Refuses a key or value that is not a string literal: the call is ignored
//!   (mechanism: `match` on `Argument::StringLiteral`/`ObjectExpression`).
//! - Refuses a receiver other than bare `localize`/`localize2` or `nls.<those>`
//!   (mechanism: `Callee` match returning `None`).
//!
//! ## Limits
//!
//! - Does not type-check or require `<Source>` to compile; it parses with
//!   `SourceType::ts()`/`SourceType::unambiguous()` and ignores parse
//!   diagnostics.
//! - Does not resolve keys built at run time or calls whose key or message is
//!   not a literal.
//! - `Tree` reads every JavaScript module under the root, including modules the
//!   server build did not compile from the pinned tree; a message is extracted
//!   from the bytes on disk, not from the source map.
//! - `Tree` skips a file it cannot read; it does not report the refusal.
//!
//! Implementation detail: `Keys`, `Messages_Keys`, `Messages_With`, `Callee`,
//! `Key_Of` and `Literal` are private helpers used only by `Fn`, `Messages`
//! and `Tree`.
//!
//! Because: extraction runs before compilation and needs only the syntax tree,
//! not type information; the server build reads the compiled modules it just
//! wrote, so the message list is a function of that tree.

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use oxc_allocator::Allocator;
use oxc_ast::ast::{
	Argument,
	CallExpression,
	Expression,
	ObjectPropertyKind,
	PropertyKey,
};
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

/// Every default message one compiled module declares, in source order.
pub fn Messages(Source:&str) -> Vec<String> {
	Messages_With(Source, SourceType::unambiguous())
}

/// Every default message one module declares, parsed with `Kind`.
fn Messages_With(Source:&str, Kind:SourceType) -> Vec<String> {
	let Allocator = Allocator::default();

	let Parsed = Parser::new(&Allocator, Source, Kind).parse();

	let mut Collector = Messages_Keys { Entries:Vec::new() };

	Collector.visit_program(&Parsed.program);

	Collector.Entries
}

/// Every default message under one compiled tree, in sorted file and source
/// order.
pub fn Tree(Root:&Path) -> Vec<String> {
	let mut Out:Vec<String> = Vec::new();

	for Each in walkdir::WalkDir::new(Root).sort_by_file_name() {
		let Ok(Entry) = Each else {
			continue;
		};

		if !Entry.file_type().is_file() {
			continue;
		}

		let Name = Entry.file_name().to_string_lossy();

		if Name == "nls.messages.js" || Name == "nls.messages.json" {
			continue;
		}

		if Name.ends_with(".d.ts") {
			continue;
		}

		let Kind = match crate::Classify::Extension::Fn(Entry.path()) {
			Some("js" | "mjs" | "cjs") => SourceType::unambiguous(),

			Some("ts" | "mts" | "cts") => SourceType::ts(),

			Some("tsx") => SourceType::tsx(),

			Some("jsx") => SourceType::jsx(),

			_ => continue,
		};

		let Ok(Text) = std::fs::read_to_string(Entry.path()) else {
			continue;
		};

		Out.extend(Messages_With(&Text, Kind));
	}

	Out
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
					let Key = It.arguments.first().and_then(Key_Of);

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

/// Collects the default message of every `localize` / `localize2` call in
/// source order, including repeats.
struct Messages_Keys {
	Entries:Vec<String>,
}

impl<'a> Visit<'a> for Messages_Keys {
	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		match Callee(&It.callee) {
			Some(Name) => {
				if Name == "localize" || Name == "localize2" {
					let Keyed = match It.arguments.first() {
						Some(First) => match First {
							Argument::StringLiteral(_)
							| Argument::NumericLiteral(_) => true,

							Argument::ObjectExpression(_) => {
								Key_Of(First).is_some()
							},

							_ => false,
						},

						None => false,
					};

					if Keyed {
						if let Some(Message) =
							It.arguments.get(1).and_then(Literal)
						{
							self.Entries.push(Message);
						}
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

/// The key of a localization call: a string literal, or an object literal with
/// a string-literal `key` property (`{ key, comment }`).
fn Key_Of(Argument:&Argument) -> Option<String> {
	match Argument {
		Argument::StringLiteral(Each) => {
			Each.value.as_str().map(|Each| Each.to_string())
		},

		Argument::ObjectExpression(Object) => {
			for One in &Object.properties {
				let ObjectPropertyKind::ObjectProperty(Prop) = One else {
					continue;
				};

				let Name = match &Prop.key {
					PropertyKey::StaticIdentifier(Ident) => Ident.name.as_str(),

					PropertyKey::StaticStringLiteral(Lit) => {
						match Lit.value.as_str() {
							Some(Each) => Each,

							None => continue,
						}
					},

					_ => continue,
				};

				if Name != "key" {
					continue;
				}

				return match &Prop.value {
					Expression::StringLiteral(Lit) => {
						Lit.value.as_str().map(|Each| Each.to_string())
					},

					_ => None,
				};
			}

			None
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
