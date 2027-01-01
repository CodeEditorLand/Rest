//! # Extension::Catalog::Dependencies_Of: one manifest's dependencies
//!
//! ## Contract
//!
//! - `Fn(&Value) -> Vec<String>`: the declared runtime dependencies of one
//!   manifest as sorted `name@range` (mechanism: `Modules::Manifest::Entries`,
//!   so every reader applies the same non-string range rule).
//!
//! ## Limits
//!
//! - A non-string range is read as `*`.

/// The declared runtime dependencies of one manifest as sorted `name@range`.
pub(super) fn Fn(Parsed: &Value) -> Vec<String> {
	let mut Out: Vec<String> =
		crate::Modules::Manifest::Entries(Parsed, "dependencies")
			.into_iter()
			.map(|(Name, Range)| crate::Modules::Manifest::Spec(&Name, &Range))
			.collect();

	Out.sort();

	Out
}

use serde_json::Value;
