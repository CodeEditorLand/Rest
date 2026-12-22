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
//! - `Watch` is a request that requires bundling; `Builder::Build` currently
//!   runs it once (`Whole`) and drives no watcher loop, because the vendored
//!   `rolldown` crate exposes no watcher API and Rest's live watching is
//!   `CLI::Run::Watch`.

/// The build a bundle runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Enum {
	/// Compile each entry on its own; the default.
	#[default]
	SingleFile,

	/// Concatenate the entries into one file.
	Bundle,

	/// Watch mode request; currently one build (see `Builder::Build`).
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
