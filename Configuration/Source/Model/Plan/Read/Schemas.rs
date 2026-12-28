//! # Model::Plan::Read::Schemas: the schemas rows from the store or generated tree
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Store::Contract::Schema::Type>, String>`: reads
//!   the `schemas` rows from the store when `Knowledge.redb` exists, else the
//!   generated `Generated/Fact/schemas.json` table.
//!
//! ## Limits
//!
//! - A missing tree reads as an empty row set.

/// Store-or-generated-tree reader for the `schemas` table.
pub(crate) fn Fn(
	Store:&std::path::Path,
) -> Result<Vec<Store::Contract::Schema::Type>, String> {

	crate::Model::Fact::Read::Fn(
		"schemas",

		Store,

		Store::Contract::Schema::Read,
	)
}
