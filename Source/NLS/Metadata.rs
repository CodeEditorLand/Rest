//! # NLS::Metadata: the `nls.metadata.json` shape
//!
//! ## What this is
//!
//! One bundle rendered as the object VS Code's localization loader reads:
//! a key mapped to `{ "value": ..., "comment": ... }`.
//!
//! ## Why it exists
//!
//! The loader's format is an external contract. Keeping the rendering in
//! one function means the bundle stays a domain value and the wire shape
//! is a projection, not a second set of fields.
//!
//! ## What it refuses
//!
//! - A comment when there is none: the key is omitted, not written empty.
//! - An entry without a value: every entry has one.
//! - A different key order: the object preserves insertion order, which is
//!   the bundle's order.

use crate::NLS::Bundle;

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
