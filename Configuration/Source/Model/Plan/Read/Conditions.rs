//! # Model::Plan::Read::Conditions: the conditions rows from the typed redb store
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Store::Contract::Condition::Type>, String>`:
//!   reads the `conditions` rows through the typed
//!   `Store::Contract::Condition::Read` family reader from `Knowledge.redb`;
//!   never from a generated JSON table.
//!
//! ## Limits
//!
//! - A missing store surfaces the shared reader's error; callers that choose a
//!   default collapse it to an empty row set.

/// Typed-store reader for the `conditions` table.
pub(crate) fn Fn(
	Store:&std::path::Path,
) -> Result<Vec<Store::Contract::Condition::Type>, String> {

	crate::Model::Fact::Read::Fn(
		"conditions",

		Store,

		Store::Contract::Condition::Read,
	)
}
