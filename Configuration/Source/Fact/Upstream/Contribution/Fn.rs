//! # Fact::Upstream::Contribution::Fn: derive the contribution fact
//!
//! ## Contract
//!
//! - `Fn(<Editor>) -> Result<Value, String>`: joins the manifest rows and the
//!   source-declared rows from the selected upstream checkout into the
//!   `Land.VSCodeContributions/1` fact object,
//!   carrying the built-in inventory (`Scanned`, `Skipped`,
//!   `SkippedDirectories`) and the normalized activation-event projection
//!   produced by `Manifests::Fn` once for every consumer.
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

	let (Extensions, Scanned, Skipped, Skipped_Directories) =
		Manifests::Fn(Editor)?;

	let Source = Source::Fn(Editor)?;

	let mut Out = json!({
		"Extensions": Extensions,
		"Scanned": Scanned,
		"Schema": "Land.VSCodeContributions/1",
		"Skipped": Skipped,
		"SkippedDirectories": Skipped_Directories,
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
