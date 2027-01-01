//! # Model::Plan::Read::Services: the services rows from the typed redb store
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Store::Contract::Service::Type>, String>`:
//!   reads the `services` rows through the typed
//!   `Store::Contract::Service::Read` family reader from `Knowledge.redb`;
//!   never from a generated JSON table.
//!
//! ## Limits
//!
//! - A missing store surfaces the shared reader's error; callers that choose a
//!   default collapse it to an empty row set.

/// Typed-store reader for the `services` table.
pub(crate) fn Fn(
	Store:&std::path::Path,
) -> Result<Vec<Store::Contract::Service::Type>, String> {

	crate::Model::Fact::Read::Fn(
		"services",

		Store,

		Store::Contract::Service::Read,
	)
}
