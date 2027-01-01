//! # Fact::Member::Menus::Fields: one menu item's command, group and when
//!
//! ## Contract
//!
//! - `MenusFieldsRow`: one menu item's `Command`, `Group` and `When` read from
//!   an object that carries them directly.
//!
//! ## Limits
//!
//! - It is private to the `Menus` module tree.

/// One menu item's `command`, `group` and `when` read from an object that
/// carries them directly.
pub(super) struct MenusFieldsRow {
	pub(super) Command: String,

	pub(super) Group: String,

	pub(super) When: String,
}
