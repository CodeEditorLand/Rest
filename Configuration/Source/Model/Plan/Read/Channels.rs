//! # Model::Plan::Read::Channels: the channels rows from the store or generated tree
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Store::Contract::Channel::Type>, String>`:
//!   reads the `channels` rows from the store when `Knowledge.redb` exists,
//!   else the generated `Generated/Fact/channels.json` table.
//!
//! ## Limits
//!
//! - A missing tree reads as an empty row set.

/// Store-or-generated-tree reader for the `channels` table.
pub(crate) fn Fn(
	Store:&std::path::Path,
) -> Result<Vec<Store::Contract::Channel::Type>, String> {

	crate::Model::Fact::Read::Fn(
		"channels",

		Store,

		Store::Contract::Channel::Read,
	)
}
