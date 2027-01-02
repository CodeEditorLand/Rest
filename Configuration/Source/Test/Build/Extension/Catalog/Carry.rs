//! # Test::Build::Extension::Catalog::Carry: one verbatim extension fixture copied from Dependency to Target
//!
//! ## Contract
//!
//! - `Struct`: the carry row (`Source`, `Directory`).
//!
//! ## Limits
//!
//! - Data declaration only; copying lives in `Stage::Carry`.

/// One verbatim extension fixture copied from `<Dependency>` to `<Target>`.
#[derive(Clone, Copy)]
pub struct Struct {
	/// Path relative to `<Dependency>` and to `<Target>`.
	pub Source: &'static str,

	/// Copy the whole directory recursively when true.
	pub Directory: bool,
}
