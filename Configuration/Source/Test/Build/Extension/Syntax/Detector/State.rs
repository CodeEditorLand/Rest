//! # Test::Build::Extension::Syntax::Detector::State: ESM detector visitor state
//!
//! ## Contract
//!
//! - `Struct`: the `Found` flag set when an ESM-only node is visited.
//!
//! ## Limits
//!
//! - Internal to `Syntax`; no behavior beyond the Visit impl.

/// Collects whether any ESM-only node was visited.
pub(in crate::Test::Build::Extension) struct Struct {
	pub(in crate::Test::Build::Extension) Found: bool,
}
