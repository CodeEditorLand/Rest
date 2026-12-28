//! # Bundle::Mode::Requires: whether a mode requires actual bundling
//!
//! ## Contract
//!
//! - `Fn(&Enum) -> bool`: false for `SingleFile`, true for `Bundle`, `Watch`
//!   and `Rolldown`.
//! - `MUST` answer `Requires` for every variant so a new mode cannot be added
//!   without the predicate seeing it (mechanism: exhaustive `match`).
//!
//! ## Limits
//!
//! - It classifies modes only; `Builder::Build` owns what each mode runs.

impl Enum {

	/// Whether this mode requires actual bundling.
	pub fn Requires(&self) -> bool {
		match self {
			Enum::SingleFile => false,

			Enum::Bundle | Enum::Watch | Enum::Rolldown => true,
		}
	}
}

use super::Enum;
