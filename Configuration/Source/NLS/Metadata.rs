//! # NLS::Metadata: the metadata shapes a loader reads
//!
//! ## Contract
//!
//! - `Fn(Bundle: &Bundle::Struct) -> serde_json::Value`: renders one language
//!   bundle as a single object mapping each entry's key to
//!   `{ "value": ..., "comment": ... }`.
//! - `Document(Modules: &[Extract::Module]) -> serde_json::Value`: renders
//!   VS Code's core `nls.metadata.json` document -
//!   `{ "keys": { moduleId: [key | { "key": ..., "comment": [...] }] },
//!   "messages": { moduleId: [message] } }`.
//! - `Keys(Modules: &[Extract::Module]) -> serde_json::Value`: renders
//!   VS Code's `nls.keys.json` document - `[[moduleId, [key, ...]], ...]`.
//! - `MUST` omit `comment` when the entry's `Comment` is `None` (mechanism:
//!   `match` on `Comment`).
//! - Refuses an entry without a value: `Entry::Struct::Value` is a `String`
//!   (mechanism: type).
//!
//! ## Limits
//!
//! - Key order follows `serde_json::Map` (sorted unless the `preserve_order`
//!   feature is enabled); insertion order is not guaranteed.
//! - Does not include the bundle's `Language` or `Hash`.
//! - Does not validate keys or values.
//! - `Document` and `Keys` take the modules in the order given; `Document`'s
//!   `keys` and `messages` objects follow `serde_json::Map` key order, while
//!   `Keys` keeps the module order as an array.
//! - An info-object key in `Document` follows `serde_json::Map` field order
//!   (`comment` sorts before `key`); JSON object order is not significant.
//!
//! Because: the loader's formats are external contracts, so the wire shapes are
//! projections of the bundle or the extracted modules rather than a second set
//! of fields.

use crate::NLS::{Bundle, Extract};

/// Render one bundle as the loader's metadata object.
pub fn Fn(Bundle:&Bundle::Struct) -> serde_json::Value {
	let mut Metadata = serde_json::Map::new();

	for Each in &Bundle.Entries {
		let mut Item = serde_json::Map::new();

		Item.insert(
			"value".to_string(),
			serde_json::Value::String(Each.Value.clone()),
		);

		match &Each.Comment {
			Some(Comment) => {
				Item.insert(
					"comment".to_string(),
					serde_json::Value::String(Comment.clone()),
				);
			},

			None => {},
		}

		Metadata.insert(Each.Key.clone(), serde_json::Value::Object(Item));
	}

	serde_json::Value::Object(Metadata)
}

/// Render modules as VS Code's core `nls.metadata.json` document.
pub fn Document(Modules:&[Extract::Module]) -> serde_json::Value {
	let mut Keys = serde_json::Map::new();

	let mut Messages = serde_json::Map::new();

	for Each in Modules {
		Keys.insert(
			Each.ModuleID.clone(),
			serde_json::Value::Array(
				Each.Keys.iter().map(|Key| Key.To_Json()).collect(),
			),
		);

		Messages.insert(
			Each.ModuleID.clone(),
			serde_json::Value::Array(
				Each.Messages
					.iter()
					.map(|Message| serde_json::Value::String(Message.clone()))
					.collect(),
			),
		);
	}

	let mut Document = serde_json::Map::new();

	Document.insert("keys".to_string(), serde_json::Value::Object(Keys));

	Document.insert(
		"messages".to_string(),
		serde_json::Value::Object(Messages),
	);

	serde_json::Value::Object(Document)
}

/// Render modules as VS Code's `nls.keys.json` document.
pub fn Keys(Modules:&[Extract::Module]) -> serde_json::Value {
	serde_json::Value::Array(
		Modules
			.iter()
			.map(|Each| {
				serde_json::Value::Array(vec![
					serde_json::Value::String(Each.ModuleID.clone()),

					serde_json::Value::Array(
						Each
							.Keys
							.iter()
							.map(|Key| {
								serde_json::Value::String(
									Key.As_str().to_string(),
								)
							})
							.collect(),
					),
				])
			})
			.collect(),
	)
}
