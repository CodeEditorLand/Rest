//! # NLS::Metadata: the `nls.metadata.json` shape
//!
//! ## Contract
//!
//! - `Fn(Bundle: &Bundle::Struct) -> serde_json::Value`: renders each entry's
//!   key as `{ "value": ..., "comment": ... }` in one JSON object.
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
//!
//! Because: the loader's format is an external contract, so the wire shape is
//! a projection of the bundle rather than a second set of fields.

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
