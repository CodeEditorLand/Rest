//! # Fact::Upstream::Contribution::Fn: derive the contribution fact
//!
//! ## Contract
//!
//! - `Fn(<Editor>) -> Result<Value, String>`: joins the manifest rows and the
//!   source-declared rows into the `Land.VSCodeContributions/1` fact object.
//! - `MUST` keep the manifest and source rows sorted and deterministic
//!   (mechanism: `Manifests::Fn`, `Source::Fn`).
//! - Refuses a failure of either collector with its message unchanged
//!   (mechanism: `?`).
//!
//! ## Limits
//!
//! - Does not write; `Write::Fn` owns the generated file.

use std::path::Path;

use serde_json::{Value, json};

use super::{Manifests, Source};

/// Derive the complete contribution fact object from the pinned Editor tree.
pub fn Fn(Editor:&Path) -> Result<Value, String> {
	let (Extensions, Scanned, Skipped) = Manifests::Fn(Editor)?;

	let Source = Source::Fn(Editor)?;

	let mut Out = json!({
		"Extensions": Extensions,
		"Scanned": Scanned,
		"Schema": "Land.VSCodeContributions/1",
		"Skipped": Skipped,
	});

	if let (Some(Target), Some(Fields)) =
		(Out.as_object_mut(), Source.as_object())
	{
		for (Key, Value) in Fields {
			Target.insert(Key.clone(), Value.clone());
		}
	}

	Ok(Out)
}
