//! # NLS::Metadata::Fn: render one bundle as metadata
//!
//! ## Contract
//!
//! - `Fn(Bundle: &Bundle::NLSBundleRow) -> serde_json::Value`: renders one language
//!   bundle as a single object mapping each entry's key to `{ "value": ...,
//!   "comment": ... }`.
//! - `MUST` omit `comment` when the entry's `Comment` is `None` (mechanism:
//!   `match` on `Comment`).
//! - Refuses an entry without a value: `Entry::NLSEntryRow::Value` is a `String`
//!   (mechanism: type).
//!
//! ## Limits
//!
//! - Key order follows `serde_json::Map`; insertion order is not guaranteed.
//! - Does not include the bundle's `Language` or `Hash`.

/// Render one bundle as the loader's metadata object.
pub fn Fn(Bundle:&Bundle::NLSBundleRow) -> serde_json::Value {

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

use crate::NLS::Bundle;
