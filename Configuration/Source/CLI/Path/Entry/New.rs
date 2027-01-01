//! # CLI::Path::Entry::New: turn the walk options into the walked entries
//!
//! ## Contract
//!
//! - `Fn(&Options::PathOptionsRow) -> Struct`: calls `Walk::Fn` once and copies
//!   `Parallel`, `Pattern`, `Output` and `Separator` from the options.
//! - `MUST` own every path component (mechanism: `Vec<Vec<String>>`).
//!
//! ## Limits
//!
//! - It does not re-walk; the entries are computed once in `Walk::Fn`.

impl PathEntryRow {
	/// Turn the walk options into the list the builders consume.
	pub fn Fn(Options: &Options::PathOptionsRow) -> Self {
		Self {
			Entry: Walk::Fn(Options),

			Parallel: Options.Parallel,

			Pattern: Options.Pattern.clone(),

			Output: Options.Output.clone(),

			Separator: Options.Separator,
		}
	}
}

use crate::CLI::Path::{Options, Walk};
use super::PathEntryRow;
