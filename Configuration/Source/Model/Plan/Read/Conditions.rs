//! # Model::Plan::Read::Conditions: the conditions rows from the store or generated tree
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Store::Contract::Condition::Type>, String>`:
//!   reads the `conditions` rows from the store when `Knowledge.redb` exists,
//!   else the generated `Generated/Fact/conditions.json` table.
//!
//! ## Limits
//!
//! - A missing tree reads as an empty row set.

/// Store-or-generated-tree reader for the `conditions` table.
pub(crate) fn Fn(
	Store:&std::path::Path,
) -> Result<Vec<Store::Contract::Condition::Type>, String> {

	crate::Model::Fact::Read::Fn(
		"conditions",

		Store,

		Store::Contract::Condition::Read,
	)
}
