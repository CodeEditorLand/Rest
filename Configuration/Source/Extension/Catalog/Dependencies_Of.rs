//! # Extension::Catalog::Dependencies_Of: one manifest's dependencies
//!
//! ## Contract
//!
//! - `Fn(&Value) -> Vec<String>`: the declared runtime dependencies of one
//!   manifest as sorted `name@range`.
//!
//! ## Limits
//!
//! - A non-string range is read as `*`.

/// The declared runtime dependencies of one manifest as sorted `name@range`.
pub(super) fn Fn(Parsed:&Value) -> Vec<String> {

	let mut Out:Vec<String> = Vec::new();

	if let Some(Map) =
		Parsed.get("dependencies").and_then(|Each| Each.as_object())

	{
		for (Name, Range) in Map {
			let Range = Range.as_str().unwrap_or("*");

			Out.push(format!("{Name}@{Range}"));
		}
	}

	Out.sort();

	Out
}

use serde_json::Value;
