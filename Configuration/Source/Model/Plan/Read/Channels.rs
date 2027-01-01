//! # Model::Plan::Read::Channels: the channels rows from the typed redb store
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Store::Contract::Channel::Type>, String>`:
//!   reads the `channels` rows through the typed
//!   `Store::Contract::Channel::Read` family reader from `Knowledge.redb`;
//!   never from a generated JSON table.
//!
//! ## Limits
//!
//! - A missing store surfaces the shared reader's error; callers that choose a
//!   default collapse it to an empty row set.

/// Typed-store reader for the `channels` table.
pub(crate) fn Fn(
	Store:&std::path::Path,
) -> Result<Vec<Store::Contract::Channel::Type>, String> {

	crate::Model::Fact::Read::Fn(
		"channels",

		Store,

		Store::Contract::Channel::Read,
	)
}
