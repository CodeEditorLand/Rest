//! # Model::Plan::Read::Extensions: the extensions rows from the typed redb store
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Store::Interface::Extension::Type>, String>`:
//!   reads the `extensions` rows through the typed
//!   `Store::Interface::Extension::Read` family reader from `Knowledge.redb`;
//!   never from a generated JSON table.
//!
//! ## Limits
//!
//! - A missing store surfaces the shared reader's error; callers that choose a
//!   default collapse it to an empty row set.

/// Typed-store reader for the `extensions` table.
pub(crate) fn Fn(
	Store:&std::path::Path,
) -> Result<Vec<Store::Interface::Extension::Type>, String> {

	crate::Model::Fact::Read::Fn(
		"extensions",

		Store,

		Store::Interface::Extension::Read,
	)
}
