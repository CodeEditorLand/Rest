//! # NLS::Extract: read the keys a source declares
//!
//! ## Contract
//!
//! - `Fn(Source: &str) -> BBTreeMap<String, String>`: parses `<Source>` as
//!   TypeScript and collects every `localize`/`localize2` call's key and
//!   default message into a key-to-default map; a call may use a bare
//!   identifier or the `nls.` receiver. The key is a string literal or an
//!   object literal with a string-literal `key` property (the `{ key, comment
//!   }` form the compiler emits); the message is the second argument's string
//!   literal.
//! - `Messages(Source: &str) -> Vec<String>`: parses `<Source>` as an
//!   unambiguous JavaScript module and returns every `localize`/`localize2`
//!   default message in source order, including repeated messages, so the
//!   server build can emit the message array VS Code's loader expects.
//! - `Modules(Root: &Path) -> Vec<Module>`: walks `<Root>` the same way as
//!   `Tree`, and returns every module that declares at least one localization
//!   with its module id, keys (a string or a `{ key, comment }` info object)
//!   and default messages in source order; a repeated key is kept per call.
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
//! - `Modules` omits a module whose calls have no literal key and default
//!   message, and keeps only an array-of-string-literal `comment`; any other
//!   comment shape is omitted from the key's info object.
//! - `Modules` treats only a string-literal or info-object key as a key: the
//!   built-code numeric index form is skipped by `Modules`, while `Messages`
//!   and `Tree` still accept it.
//!
//! Implementation detail: `Keys`, `Messages_Keys`, `Messages_With`, `Callee`,
//! `Key_Of`, `Literal`, `Module_Keys`, `Module_Of` and `Module_ID` are helpers
//! used by `Fn`, `Messages`, `Modules`, `Tree` and `NLS::Replace`.
//!
//! Because: extraction runs before compilation and needs only the syntax tree,
//! not type information; the server build reads the compiled modules it just
//! wrote, so the message list is a function of that tree.

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use oxc_allocator::Allocator;
use oxc_ast::ast::{
	Argument,
	ArrayExpressionElement,
	CallExpression,
	Expression,
	ObjectPropertyKind,
	PropertyKey,
};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use oxc_span::SourceType;

/// One localization key as it is written: a string literal or an info object
/// with an optional translator comment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Key {
	/// `localize('key', ...)`.
	Name(String),

	/// `localize({ key: 'key', comment: [...] }, ...)`.
	Info {
		/// The key text.
		Key:String,

		/// The translator comments, when the info object carries an array of
		/// string literals.
		Comment:Option<Vec<String>>,
	},
}

impl Key {
	/// The key text, without translator metadata.
	pub fn As_str(&self) -> &str {
		match self {
			Key::Name(Each) => Each,

			Key::Info { Key, .. } => Key,
		}
	}

	/// The key as the metadata document renders it: a string, or an info
	/// object with its comment.
	pub fn To_Json(&self) -> serde_json::Value {
		match self {
			Key::Name(Each) => serde_json::Value::String(Each.clone()),

			Key::Info { Key, Comment } => {
				let mut Item = serde_json::Map::new();

				Item.insert(
					"key".to_string(),
					serde_json::Value::String(Key.clone()),
				);

				if let Some(Comment) = Comment {
					Item.insert(
						"comment".to_string(),
						serde_json::Value::Array(
							Comment
								.iter()
								.map(|Each| {
									serde_json::Value::String(Each.clone())
								})
								.collect(),
						),
					);
				}

				serde_json::Value::Object(Item)
			},
		}
	}
}

/// One module's localization keys and default messages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Module {
	/// The module id: its path relative to the walked root with `/` separators
	/// and its script extension removed.
	pub ModuleID:String,

	/// The keys in source order.
	pub Keys:Vec<Key>,

	/// The default messages in source order, aligned with `Keys`.
	pub Messages:Vec<String>,
}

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

/// Every module under one tree that declares a localization, in sorted file
/// order.
pub fn Modules(Root:&Path) -> Vec<Module> {
	let mut Out:Vec<Module> = Vec::new();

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

		let Collected = Module_Of(&Text, Kind);

		if Collected.Keys.is_empty() {
			continue;
		}

		Out.push(Module {
			Keys:Collected.Keys,

			Messages:Collected.Messages,

			ModuleID:Module_ID(Root, Entry.path()),
		});
	}

	Out
}

/// The keys and messages one module declares, parsed with `Kind`.
fn Module_Of(Source:&str, Kind:SourceType) -> Module_Keys {
	let Allocator = Allocator::default();

	let Parsed = Parser::new(&Allocator, Source, Kind).parse();

	let mut Collector = Module_Keys { Keys:Vec::new(), Messages:Vec::new() };

	Collector.visit_program(&Parsed.program);

	Collector
}

/// The module id of one file: its path relative to `Root`, with `/` separators
/// and the script extension removed.
fn Module_ID(Root:&Path, Path:&Path) -> String {
	let Relative = Path.strip_prefix(Root).unwrap_or(Path);

	let Text = Relative.to_string_lossy().replace('\\', "/");

	let Extension = crate::Classify::Extension::Fn(Path).unwrap_or("");

	match Extension {
		"js" | "mjs" | "cjs" | "ts" | "mts" | "cts" | "tsx" | "jsx" => {
			let Suffix = format!(".{Extension}");

			Text.strip_suffix(Suffix.as_str()).unwrap_or(&Text).to_string()
		},

		_ => Text,
	}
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
					let Key = It
						.arguments
						.first()
						.and_then(Key_Of)
						.map(|Each| Each.As_str().to_string());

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
						Some(First) => {
							match First {
								Argument::StringLiteral(_)
								| Argument::NumericLiteral(_) => true,

								Argument::ObjectExpression(_) => {
									Key_Of(First).is_some()
								},

								_ => false,
							}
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

/// Collects every key and default message of one module in source order,
/// keeping repeated keys.
struct Module_Keys {
	Keys:Vec<Key>,

	Messages:Vec<String>,
}

impl<'a> Visit<'a> for Module_Keys {
	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		match Callee(&It.callee) {
			Some(Name) => {
				if Name == "localize" || Name == "localize2" {
					let Key = It.arguments.first().and_then(Key_Of);

					let Message = It.arguments.get(1).and_then(Literal);

					if let (Some(Key), Some(Message)) = (Key, Message) {
						self.Keys.push(Key);

						self.Messages.push(Message);
					}
				}
			},

			None => {},
		}

		walk::walk_call_expression(self, It);
	}
}

/// The called name, when it is `localize`, `localize2` or `nls.<those>`.
pub(crate) fn Callee(Callee:&Expression) -> Option<String> {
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
pub(crate) fn Key_Of(Argument:&Argument) -> Option<Key> {
	match Argument {
		Argument::StringLiteral(Each) => {
			Each.value.as_str().map(|Each| Key::Name(Each.to_string()))
		},

		Argument::ObjectExpression(Object) => {
			let mut Key_Text:Option<String> = None;

			let mut Comment:Option<Vec<String>> = None;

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
					match Name {
						"comment" => {
							if let Expression::ArrayExpression(Array) =
								&Prop.value
							{
								let mut Items:Vec<String> = Vec::new();

								let mut Valid = true;

								for Element in &Array.elements {
									match Element {
										ArrayExpressionElement::StringLiteral(
											Lit,
										) => match Lit.value.as_str() {
											Some(Text) => {
												Items.push(
													Text.to_string(),
												);
											},

											None => {
												Valid = false;

												break;
											},
										},

										_ => {
											Valid = false;

											break;
										},
									}
								}

								if Valid {
									Comment = Some(Items);
								}
							}
						},

						_ => {},
					}

					continue;
				}

				if let Expression::StringLiteral(Lit) = &Prop.value {
					Key_Text = Lit.value.as_str().map(|Each| Each.to_string());
				}
			}

			Key_Text.map(|Key| Key::Info { Key, Comment })
		},

		_ => None,
	}
}

/// The value of a string-literal argument.
pub(crate) fn Literal(Argument:&Argument) -> Option<String> {
	match Argument {
		Argument::StringLiteral(Each) => {
			Each.value.as_str().map(|Each| Each.to_string())
		},

		_ => None,
	}
}
