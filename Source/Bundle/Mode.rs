//! # Bundle::Mode: which build a bundle runs
//!
//! ## What this is
//!
//! The four modes: single-file compilation, one concatenated bundle, a
//! watched bundle, and the esbuild fallback, plus the predicate that says
//! whether a mode actually bundles.
//!
//! ## Why it exists
//!
//! `Configuration::Bundle::Struct::Requires` and the builder's dispatch both
//! ask the same question. One enum answers it once, so a fifth mode cannot
//! be added without the predicate seeing it.
//!
//! ## What it refuses
//!
//! - A mode that means nothing: every variant names a build the builder
//!   runs.
//! - A default of bundling: single-file compilation is the default, because
//!   it is what a caller who says nothing gets.
//! - An implicit fallback: esbuild is a mode, never a rescue.

/// The build a bundle runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Enum {
	/// Compile each entry on its own; the default.
	#[default]
	SingleFile,

	/// Concatenate the entries into one file.
	Bundle,

	/// Rebuild on change.
	Watch,

	/// Build through esbuild.
	Esbuild,
}

impl Enum {
	/// Whether this mode requires actual bundling.
	pub fn Requires(&self) -> bool {
		match self {
			Enum::SingleFile => false,

			Enum::Bundle | Enum::Watch | Enum::Esbuild => true,
		}
	}
}
