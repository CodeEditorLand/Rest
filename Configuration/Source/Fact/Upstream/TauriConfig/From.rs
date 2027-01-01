//! # Fact::Upstream::TauriConfig::From: a parsed config value as key rows
//!
//! ## Contract
//!
//! - `Fn(<Text>, <Root>) -> Vec<Row>`: reflects every entry of the root object
//!   in parent-before-children order; the root object itself has no row.
//! - `MUST` keep the origin of every row through one per-call line cache
//!   (mechanism: `Walk::Fn` with `Origin::Fn`).
//! - Refuses a non-object root with an empty list (mechanism: `match`).
//!
//! ## Limits
//!
//! - Reads the root object only; a scalar or array root yields no row.
//! - Order follows the JSON object's map order, not source order.

/// Collect every entry of a parsed config value in parent-before-children
/// order.
pub fn Fn(Text: &str, Root: &Value) -> Vec<Common::TauriConfig::Row::Row> {
	let mut Out: Vec<Common::TauriConfig::Row::Row> = Vec::new();

	let mut Cache: BBTreeMap<String, u32> = BBTreeMap::new();

	match Root {
		Value::Object(Map) => {
			for (Key, Each) in Map {
				super::Walk::Fn(Text, Key, Key, Each, &mut Cache, &mut Out);
			}
		},

		_ => {},
	}

	Out
}

use bbtree::unsync::BBTreeMap;
use serde_json::Value;
