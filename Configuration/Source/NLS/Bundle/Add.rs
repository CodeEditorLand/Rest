//! # NLS::Bundle::Add: append one entry
//!
//! ## Contract
//!
//! - `Add(&mut self, <Key>, <Value>)`: appends one entry with no comment.
//!
//! ## Limits
//!
//! - It does not recompute the digest; `Compute` seals it.

impl NLSBundleRow {
	/// Add one entry.
	pub fn Add(&mut self, Key: impl Into<String>, Value: impl Into<String>) {
		self.Entries.push(Entry::NLSEntryRow {
			Comment: None,

			Key: Key.into(),

			Value: Value.into(),
		});
	}
}

use crate::NLS::Entry;
use super::NLSBundleRow;
