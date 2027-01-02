//! # Test::Build::Extension::Catalog::Compile: one upstream extension test compile root
//!
//! ## Contract
//!
//! - `Struct`: the compile root row (`ID`, `Extension`, `Source`, `Output`, `Escape`, `Skip`).
//!
//! ## Limits
//!
//! - Data declaration only; staging lives in the sibling categories.

/// One upstream extension test compile root.
#[derive(Clone, Copy)]
pub struct Struct {
	/// Stable identifier used by `Suite.Compile`.
	pub ID: &'static str,

	/// Extension directory name below `<Dependency>/extensions`.
	pub Extension: &'static str,

	/// Source directory relative to `<Dependency>`.
	pub Source: &'static str,

	/// Output directory relative to `<Target>`.
	pub Output: &'static str,

	/// Parent-relative import patterns that leave this compile root and must
	/// stay external (product `out/` siblings or the staged test runner).
	pub Escape: &'static [&'static str],

	/// Relative source prefixes below `Source` to leave out of this compile
	/// root (for example the TypeScript extension's desktop `smoke/` suite).
	pub Skip: &'static [&'static str],
}
