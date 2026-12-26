//! # Model::Plan::Read::Commands: the commands rows from the store or generated tree
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Store::Contract::Command::Type>, String>`:
//!   reads the `commands` rows from the store when `Knowledge.redb` exists,
//!   else the generated `Generated/Fact/commands.json` table.
//!
//! ## Limits
//!
//! - A missing tree reads as an empty row set.

/// Store-or-generated-tree reader for the `commands` table.
pub(crate) fn Fn(
	Store:&std::path::Path,
) -> Result<Vec<Store::Contract::Command::Type>, String> {

	crate::Model::Fact::Read::Fn(
		"commands",

		Store,

		Store::Contract::Command::Read,
	)
}
