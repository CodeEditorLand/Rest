//! # CLI::Entry: the walk's answer
//!
//! ## What this is
//!
//! One build target per walked path, each split into its components, plus
//! the order and the suffix the builders need.
//!
//! ## Why it exists
//!
//! `Walk` answers a list of paths; the builders need the list and the two
//! flags that decide how it is consumed. Naming the pair here means the
//! parallel and sequential builders take one value instead of four
//! arguments.
//!
//! ## What it refuses
//!
//! - A second walk: the entries are computed once, in `Walk::Fn`.
//! - A borrowed path: every entry is an owned `String`, so a builder can
//!   move one into a task.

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
