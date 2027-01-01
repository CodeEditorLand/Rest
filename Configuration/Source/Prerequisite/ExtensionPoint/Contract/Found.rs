//! # Prerequisite::ExtensionPoint::Contract::Found: what one pass found
//!
//! ## Contract
//!
//! - `ContractFoundRow`: what one pass found - the names it read and the
//!   descriptors it saw but could not resolve.
//!
//! ## Limits
//!
//! - It carries names only; the caller compares them with the committed table.

/// What one pass found.
pub struct ContractFoundRow {
	/// The names it read.
	pub Names: bbtree::unsync::BBTreeSet<String>,

	/// Descriptors it saw but could not resolve.
	pub Unresolved: usize,
}
