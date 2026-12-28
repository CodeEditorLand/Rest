//! # Model::Plan::Read::Workarounds: the workarounds rows from the store or generated tree
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Store::Workflow::Workaround::Type>, String>`:
//!   reads the `workarounds` rows from the store when `Knowledge.redb` exists,
//!   else the generated `Generated/Fact/workarounds.json` table.
//!
//! ## Limits
//!
//! - A missing tree reads as an empty row set.

/// Store-or-generated-tree reader for the `workarounds` table.
pub(crate) fn Fn(
	Store:&std::path::Path,
) -> Result<Vec<Store::Workflow::Workaround::Type>, String> {

	crate::Model::Fact::Read::Fn(
		"workarounds",

		Store,

		Store::Workflow::Workaround::Read,
	)
}
