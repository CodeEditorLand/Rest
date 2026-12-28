//! # Model::Plan::Read::Extensions: the extensions rows from the store or generated tree
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Store::Interface::Extension::Type>, String>`:
//!   reads the `extensions` rows from the store when `Knowledge.redb` exists,
//!   else the generated `Generated/Fact/extensions.json` table.
//!
//! ## Limits
//!
//! - A missing tree reads as an empty row set.

/// Store-or-generated-tree reader for the `extensions` table.
pub(crate) fn Fn(
	Store:&std::path::Path,
) -> Result<Vec<Store::Interface::Extension::Type>, String> {

	crate::Model::Fact::Read::Fn(
		"extensions",

		Store,

		Store::Interface::Extension::Read,
	)
}
