//! # Model::Plan::Read::Services: the services rows from the store or generated tree
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Store::Contract::Service::Type>, String>`:
//!   reads the `services` rows from the store when `Knowledge.redb` exists,
//!   else the generated `Generated/Fact/services.json` table.
//!
//! ## Limits
//!
//! - A missing tree reads as an empty row set.

/// Store-or-generated-tree reader for the `services` table.
pub(crate) fn Fn(
	Store:&std::path::Path,
) -> Result<Vec<Store::Contract::Service::Type>, String> {

	crate::Model::Fact::Read::Fn(
		"services",

		Store,

		Store::Contract::Service::Read,
	)
}
