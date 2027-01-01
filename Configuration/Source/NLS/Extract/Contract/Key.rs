//! # NLS::Extract::Contract::Key: one localization key as written
//!
//! ## Contract
//!
//! - `ContractKeyEnum`: one localization key as it is written: a string literal
//!   (`Name`) or an info object with an optional translator comment (`Info`).
//!
//! ## Limits
//!
//! - The comment is kept only when it is an array of string literals.

pub mod As_str;

pub mod To_JSON;

/// One localization key as it is written: a string literal or an info object
/// with an optional translator comment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContractKeyEnum {
	/// `localize('key', ...)`.
	Name(String),

	/// `localize({ key: 'key', comment: [...] }, ...)`.
	Info {
		/// The key text.
		Key: String,

		/// The translator comments, when the info object carries an array of
		/// string literals.
		Comment: Option<Vec<String>>,
	},
}
