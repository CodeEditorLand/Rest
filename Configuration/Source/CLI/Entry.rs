//! # CLI::Entry: the walk's answer
//!
//! ## Contract
//!
//! - `Struct`: the walked entries, the parallel flag, the suffix pattern and
//!   the path separator.
//! - `Struct::Fn(&Options::Struct) -> Struct`: calls `Walk::Fn` once and copies
//!   `Parallel`, `Pattern` and `Separator` from the options.
//! - `MUST` own every path component (mechanism: `Vec<Vec<String>>`).
//!
//! ## Limits
//!
//! - It does not re-walk; the entries are computed once in `Walk::Fn`.

use crate::CLI::{Options, Walk};

/// Every walked path, component by component, and how to build it.
#[derive(Debug, Clone)]
pub struct Struct {

	/// Each walked path, component by component.
	pub Entry:Vec<Vec<String>>,

	/// Whether the entries are built in parallel.
	pub Parallel:bool,

	/// The suffix every entry carries.
	pub Pattern:String,

	/// The separator the path was split on.
	pub Separator:char,
}

impl Struct {

	/// Turn the walk options into the list the builders consume.
	pub fn Fn(Options:&Options::Struct) -> Self {
		Self {
			Entry:Walk::Fn(Options),

			Parallel:Options.Parallel,

			Pattern:Options.Pattern.clone(),

			Separator:Options.Separator,
		}
	}
}
