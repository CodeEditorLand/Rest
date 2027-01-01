//! # NLS::Extract::Contract::Key::As_str: the key text without metadata
//!
//! ## Contract
//!
//! - `As_str(&self) -> &str`: the key text, without translator metadata.
//!
//! ## Limits
//!
//! - It borrows the stored text; it does not normalise it.

impl ContractKeyEnum {

	/// The key text, without translator metadata.
	pub fn As_str(&self) -> &str {
		match self {
			ContractKeyEnum::Name(Each) => Each,

			ContractKeyEnum::Info { Key, .. } => Key,
		}
	}
}

use super::ContractKeyEnum;
