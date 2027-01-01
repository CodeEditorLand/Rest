//! # Bundle::Builder::Entry::Add: add an entry point
//!
//! ## Contract
//!
//! - `Add(&mut self, Entry::BundleEntryRow)`: adds the entry's source when it is an
//!   entry point and not already listed.
//!
//! ## Limits
//!
//! - It records only the source path; a dependency entry is ignored.

impl BundleBuilder {

	/// Add an entry point.
	pub fn Add(&mut self, Entry: Entry::BundleEntryRow) {
		match Entry.IsEntry && !self.Config.Entries.contains(&Entry.Source) {
			true => {
				self.Config.Entries.push(Entry.Source.clone());
			},

			false => {},
		}
	}
}

use crate::Bundle::Entry;

use super::super::BundleBuilder;
