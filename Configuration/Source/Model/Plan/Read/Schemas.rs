//! # Model::Plan::Read::Schemas: the schemas rows from the typed redb store
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Store::Contract::Schema::Type>, String>`: reads
//!   the `schemas` rows through the typed `Store::Contract::Schema::Read`
//!   family reader from `Knowledge.redb`; never from a generated JSON table.
//!
//! ## Limits
//!
//! - A missing store surfaces the shared reader's error; callers that choose a
//!   default collapse it to an empty row set.

/// Typed-store reader for the `schemas` table.
pub(crate) fn Fn(
	Store:&std::path::Path,
) -> Result<Vec<Store::Contract::Schema::Type>, String> {

	crate::Model::Fact::Read::Fn(
		"schemas",

		Store,

		Store::Contract::Schema::Read,
	)
}
