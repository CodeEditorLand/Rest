//! # Configure::Terminal::Finder: find a property's default literal
//!
//! ## Contract
//!
//! - `TerminalFinderRow`: finds the `default` literal inside the property whose
//!   id matches
//!   - `Property`, `From`, `Inside` and `Hit`.
//!
//! ## Limits
//!
//! - It is private to the `Terminal` module tree.

pub mod ImplVisit;

/// Finds the `default` literal inside the property whose id matches.
pub(super) struct TerminalFinderRow<'a> {
	pub(super) Property: &'a str,

	pub(super) From: &'a str,

	pub(super) Inside: bool,

	pub(super) Hit: Option<(u32, u32)>,
}
