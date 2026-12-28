//! # NLS::Extract::Contract::Key::As_str: the key text without metadata
//!
//! ## Contract
//!
//! - `As_str(&self) -> &str`: the key text, without translator metadata.
//!
//! ## Limits
//!
//! - It borrows the stored text; it does not normalise it.

impl Enum {

	/// The key text, without translator metadata.
	pub fn As_str(&self) -> &str {
		match self {
			Enum::Name(Each) => Each,

			Enum::Info { Key, .. } => Key,
		}
	}
}

use super::Enum;
