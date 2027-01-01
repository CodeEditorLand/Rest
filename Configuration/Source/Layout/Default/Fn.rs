//! # Layout::Default::Fn: Rest's own product layout
//!
//! ## Contract
//!
//! - `Fn() -> Struct`: the two trees and three directory names Rest itself
//!   builds with, as relative paths.
//!
//! ## Limits
//!
//! - Every value is relative to the run's working directory (`Element/Rest` for
//!   a build, the crate root for a test); nothing here resolves or validates a
//!   path.
//! - Does not read another Element's `Target`; this is Rest's own product tree
//!   only.

/// The layout Rest's own product is built with.
pub fn Fn() -> RestLayoutRow {
	RestLayoutRow {
		Dependency: "../../Dependency/Microsoft/Dependency/Editor",

		Extension: "extensions",

		Out: "out",

		Source: "src",

		Target: "../Rest/Target/Microsoft/VSCode",
	}
}

use super::super::RestLayoutRow;
