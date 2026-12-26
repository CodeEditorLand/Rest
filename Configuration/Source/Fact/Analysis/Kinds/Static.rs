//! # Fact::Analysis::Kinds::Static: the default table built once and cached
//!
//! ## Contract
//!
//! - `Fn() -> &'static [Store::Knowledge::FactKind::Type]`: the default table
//!   built once and cached, for read-only callers (a per-file scan must not
//!   rebuild it).
//!
//! ## Limits
//!
//! - The cache is process-wide and never cleared; a changed table needs a new
//!   process.

/// The default table built once and cached, for read-only callers.
///
/// A per-file scan passes this slice to `Fact::Analysis::Match` instead of
/// rebuilding the rows (hundreds of allocations) on every file.
pub fn Fn() -> &'static [Store::Knowledge::FactKind::Type] {

	static Cached:std::sync::OnceLock<Vec<Store::Knowledge::FactKind::Type>> =
		std::sync::OnceLock::new();

	Cached.get_or_init(Defaults::Fn)
}

use super::Defaults;
