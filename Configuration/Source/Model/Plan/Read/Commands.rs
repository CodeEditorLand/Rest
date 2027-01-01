//! # Model::Plan::Read::Commands: the commands rows from the typed redb store
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Store::Contract::Command::Type>, String>`:
//!   reads the `commands` rows through the typed
//!   `Store::Contract::Command::Read` family reader from `Knowledge.redb`;
//!   never from a generated JSON table.
//!
//! ## Limits
//!
//! - A missing store surfaces the shared reader's error; callers that choose a
//!   default collapse it to an empty row set.

/// Typed-store reader for the `commands` table.
pub(crate) fn Fn(
	Store:&std::path::Path,
) -> Result<Vec<Store::Contract::Command::Type>, String> {

	crate::Model::Fact::Read::Fn(
		"commands",

		Store,

		Store::Contract::Command::Read,
	)
}
