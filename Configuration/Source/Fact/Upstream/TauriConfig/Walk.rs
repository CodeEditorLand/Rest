//! # Fact::Upstream::TauriConfig::Walk: one config value and its children as rows
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Value>, <Out>)`: pushes one row for `<Value>` at `<Path>`,
//!   then one row per nested object property (`<Path>.<Key>`) or array element
//!   (`<Path>[<Index>]`), parent before children.
//! - `MUST` carry the origin of every row as the file plus `<Path>` (mechanism:
//!   `Origin::Fn`).
//! - Refuses no value: a scalar pushes its own row and stops (mechanism:
//!   `match`).
//!
//! ## Limits
//!
//! - Recursive over the JSON tree; a deeply nested config can exhaust the
//!   stack.
//! - An array element's origin names its indexed path, not its own line.

/// Walk one config value at `Path` and push its rows.
pub fn Fn(
	Path: &str,

	Value: &Value,

	Out: &mut Vec<Common::TauriConfig::Row::Row>,
) {
	Out.push(Common::TauriConfig::Row::Row {
		Key: Path.to_string(),

		Value: super::Value::Fn(Value),

		Kind: super::Kind::Fn(Value),

		Origin: super::Origin::Fn(Path),
	});

	match Value {
		Value::Object(Map) => {
			for (Key, Each) in Map {
				Fn(&format!("{Path}.{Key}"), Each, Out);
			}
		},

		Value::Array(Items) => {
			for (Index, Each) in Items.iter().enumerate() {
				Fn(&format!("{Path}[{Index}]"), Each, Out);
			}
		},

		_ => {},
	}
}

use serde_json::Value;
