//! # Build: the walk's per-entry build
//!
//! ## Contract
//!
//! - `Fn(&str) -> Result<BBTreeMap<u64, (String, String)>, Box<dyn Error>>`:
//!   the operation the walk calls once per entry; returns an empty result map.
//! - `MUST NOT` report an entry as compiled: the map is empty until per-entry
//!   compilation is wired to `Compiler::Struct::Compile` (mechanism: the
//!   returned empty `BBTreeMap`).
//!
//! ## Limits
//!
//! - It performs no compilation and ignores its `Entry` argument.
//! - The `compile` verb does not use this path; it goes through
//!   `Compiler::Run::Fn`.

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
