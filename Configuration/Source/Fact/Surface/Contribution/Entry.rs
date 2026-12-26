//! # Fact::Surface::Contribution::Entry: the identifier of one contribution entry
//!
//! ## Contract
//!
//! - `Fn(&Value) -> Option<String>`: the first non-empty string among the known
//!   identifier keys `command`, `id`, `title`, `path`, `language`, `view`,
//!   `name` on the entry object.
//! - Refuses a non-object entry or one with no non-empty known key with `None`
//!   (mechanism: `Option`/loop fallthrough).
//!
//! ## Limits
//!
//! - Checks a fixed key list in order; a contribution identified by another key
//!   answers `None`.
//! - Does not trim the string: whitespace-only text counts as non-empty.

/// The identifier of one contribution entry: the first string field among the
/// known identifier keys.
pub fn Fn(Item:&Value) -> Option<String> {

	for Key in ["command", "id", "title", "path", "language", "view", "name"] {
		if let Some(Text) = Item.get(Key).and_then(|Each| Each.as_str()) {
			if !Text.is_empty() {
				return Some(Text.to_string());
			}
		}
	}

	None
}

use serde_json::Value;
