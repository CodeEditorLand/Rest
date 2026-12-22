//! # Bundle::Mode: which build a bundle runs
//!
//! ## Contract
//!
//! - `Enum`: the build a bundle runs (`SingleFile`, `Bundle`, `Watch`,
//!   `Rolldown`); `SingleFile` is the default.
//! - `Enum::Requires(&self) -> bool`: whether the mode requires actual bundling
//!   - false for `SingleFile`, true for the other three.
//! - `MUST` answer `Requires` for every variant so a new mode cannot be added
//!   without the predicate seeing it (mechanism: exhaustive `match`).
//!
//! ## Limits
//!
//! - It classifies modes only; `Builder::Build` owns what each mode runs.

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

	/// Build through Rolldown.
	Rolldown,
}

impl Enum {
	/// Whether this mode requires actual bundling.
	pub fn Requires(&self) -> bool {
		match self {
			Enum::SingleFile => false,

			Enum::Bundle | Enum::Watch | Enum::Rolldown => true,
		}
	}
}
