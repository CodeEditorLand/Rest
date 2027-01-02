//! # Test::Build::Extension::Report::Empty: the empty report for an upstream tree without an extensions/ root
//!
//! ## Contract
//!
//! - `Report::Empty() -> Self`: zero `Cached`/`Converted` counts and empty `Modules`, `Fixtures` and `Runner` vectors.
//!
//! ## Limits
//!
//! - No I/O; returns literal defaults.

impl Report {
	/// The empty report for an upstream tree without an `extensions/` root.
	pub fn Empty() -> Self {
		Self {
			Cached: 0,

			Converted: 0,

			Fixtures: Vec::new(),

			Modules: Vec::new(),

			Runner: Vec::new(),
		}
	}
}

use super::Model::Struct as Report;
