//! # Configure::EditContext::Edit: one replacement of a boolean default
//!
//! ## Contract
//!
//! - `EditContextEdit`: one replacement of a boolean default - `Start`, `End`
//!   and the `Expected` text.
//!
//! ## Limits
//!
//! - It is private to the `EditContext` module tree.

/// One replacement of a boolean default.
pub(super) struct EditContextEdit {
	pub(super) Start: usize,

	pub(super) End: usize,

	pub(super) Expected: String,
}
