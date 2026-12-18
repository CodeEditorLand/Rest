//! # NLS::Generate: one language's bundle from a key map
//!
//! ## What this is
//!
//! The generation step: a key-to-value map becomes a sealed bundle for the
//! named language.
//!
//! ## Why it exists
//!
//! Extraction returns a map, the writer needs a bundle, and the metadata
//! writer needs the same bundle. One function turns the first into the
//! second, so the digest is sealed in exactly one place.
//!
//! ## What it refuses
//!
//! - A second digest: `Bundle::Struct::Compute` seals it, here.
//! - A language inferred from the map: the language is an argument.
//! - A partial bundle: every entry of the map is carried.

use bbtree::unsync::BBTreeMap;

use crate::NLS::Bundle;

/// Build and seal one language's bundle.
pub fn Fn(Entries:&BBTreeMap<String, String>, Language:&str) -> Bundle::Struct {
	let mut Result = Bundle::Struct::Fn(Language);

	for (Key, Value) in Entries {
		Result.Add(Key, Value);
	}

	Result.Compute();

	Result
}
