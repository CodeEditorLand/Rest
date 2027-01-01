//! # NLS::Extract::Contract::Module: one module's keys and messages
//!
//! ## Contract
//!
//! - `ContractModuleRow`: one module's localization keys and default messages:
//!   `ModuleID` (path relative to the walked root, `/` separators, script
//!   extension removed), `Keys` and `Messages` in source order.
//!
//! ## Limits
//!
//! - `Messages` is aligned with `Keys`.

/// One module's localization keys and default messages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContractModuleRow {
	/// The module id: its path relative to the walked root with `/` separators
	/// and its script extension removed.
	pub ModuleID: String,

	/// The keys in source order.
	pub Keys: Vec<Key>,

	/// The default messages in source order, aligned with `Keys`.
	pub Messages: Vec<String>,
}

use super::Key::ContractKeyEnum as Key;
