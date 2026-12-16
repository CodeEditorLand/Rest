//! # Build: the walk's per-entry build
//!
//! ## What this is
//!
//! The operation the walk calls once per entry. Today it is a placeholder:
//! it records no compilation and returns an empty result map.
//!
//! ## Why it exists
//!
//! The default path (no verb) is a tree walk, and the walk needs one
//! operation to call. Keeping the placeholder named means the two builders
//! have one call site each and the real per-entry compilation can replace
//! this body without moving either of them.
//!
//! ## What it refuses
//!
//! - A silent claim: it returns an empty map, and `CLI::Summary` prints what it
//!   received, so nothing is reported as compiled that was not.
//! - A second build path: the `compile` verb goes through `Compiler::Run::Fn`,
//!   which is the OXC pipeline.

use bbtree::BBTreeMap;

/// Build one entry and return the result map.
///
/// The map is empty until the per-entry compilation is wired to
/// `Compiler::Struct::Compile`.
pub async fn Fn(
	_Entry:&str,
) -> Result<BBTreeMap<u64, (String, String)>, Box<dyn std::error::Error>> {
	Ok(BBTreeMap::new())
}
