//! # Fact::Upstream::TauriConfig::From: a parsed config value as key rows
//!
//! ## Contract
//!
//! - `Fn(<Root>) -> Vec<Row>`: reflects every entry of the root object in
//!   parent-before-children order; the root object itself has no row.
//! - `MUST` carry the origin of every row as the file plus the row's key path
//!   (mechanism: `Walk::Fn` with `Origin::Fn`).
//! - Refuses a non-object root with an empty list (mechanism: `match`).
//!
//! ## Limits
//!
//! - Reads the root object only; a scalar or array root yields no row.
//! - Order follows the JSON object's map order, not source order.

/// Collect every entry of a parsed config value in parent-before-children
/// order.
pub fn Fn(Root: &Value) -> Vec<Common::TauriConfig::Row::Row> {
	let mut Out: Vec<Common::TauriConfig::Row::Row> = Vec::new();

	match Root {
		Value::Object(Map) => {
			for (Key, Each) in Map {
				super::Walk::Fn(Key, Each, &mut Out);
			}
		},

		_ => {},
	}

	Out
}

use serde_json::Value;
