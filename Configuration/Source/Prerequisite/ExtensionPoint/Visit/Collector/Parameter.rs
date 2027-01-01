//! # Prerequisite::ExtensionPoint::Visit::Collector::Parameter: a parameter position
//!
//! ## Contract
//!
//! - `Parameter(&self, <Name>) -> Option<(String, usize)>`: the enclosing
//!   function's name and the index of a parameter, if any.
//!
//! ## Limits
//!
//! - Only the innermost function on the stack is inspected.

impl VisitCollectorRow {
	/// The enclosing function's name and the index of a parameter, if any.
	pub(crate) fn Parameter(&self, Name: &str) -> Option<(String, usize)> {
		let (Function, Parameters) = self.Stack.last()?;

		let Function = Function.clone()?;

		Some((Function, Parameters.iter().position(|Each| Each == Name)?))
	}
}

use super::VisitCollectorRow;
