//! # Fact::Upstream::TauriConfig::Walk: one config value and its children as rows
//!
//! ## Contract
//!
//! - `Fn(<Text>, <Path>, <LineKey>, <Value>, <Cache>, <Out>)`: pushes one row
//!   for `<Value>` at `<Path>` (origin attributed to `<LineKey>`), then one row
//!   per nested object property (`<Path>.<Key>`) or array element
//!   (`<Path>[<Index>]`), parent before children.
//! - `MUST` carry the origin of every row through the shared cache (mechanism:
//!   `Origin::Fn`).
//! - Refuses no value: a scalar pushes its own row and stops (mechanism:
//!   `match`).
//!
//! ## Limits
//!
//! - Recursive over the JSON tree; a deeply nested config can exhaust the
//!   stack.
//! - An array element reuses the enclosing key's origin line, not its own.

/// Walk one config value at `Path`, attributing its origin to `LineKey`.
pub fn Fn(
	Text: &str,

	Path: &str,

	LineKey: &str,

	Value: &Value,

	Cache: &mut BBTreeMap<String, u32>,

	Out: &mut Vec<Common::TauriConfig::Row::Row>,
) {
	Out.push(Common::TauriConfig::Row::Row {
		Key: Path.to_string(),

		Value: super::Value::Fn(Value),

		Kind: super::Kind::Fn(Value),

		Origin: super::Origin::Fn(Cache, Text, LineKey),
	});

	match Value {
		Value::Object(Map) => {
			for (Key, Each) in Map {
				Fn(Text, &format!("{Path}.{Key}"), Key, Each, Cache, Out);
			}
		},

		Value::Array(Items) => {
			for (Index, Each) in Items.iter().enumerate() {
				Fn(
					Text,
					&format!("{Path}[{Index}]"),
					LineKey,
					Each,
					Cache,
					Out,
				);
			}
		},

		_ => {},
	}
}

use bbtree::unsync::BBTreeMap;
use serde_json::Value;
