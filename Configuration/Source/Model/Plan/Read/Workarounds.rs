//! # Model::Plan::Read::Workarounds: the workarounds rows from the typed redb store
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Store::Workflow::Workaround::Type>, String>`:
//!   reads the `workarounds` rows through the typed
//!   `Store::Workflow::Workaround::Read` family reader from `Knowledge.redb`;
//!   never from a generated JSON table.
//!
//! ## Limits
//!
//! - A missing store surfaces the shared reader's error; callers that choose a
//!   default collapse it to an empty row set.

/// Typed-store reader for the `workarounds` table.
pub(crate) fn Fn(
	Store:&std::path::Path,
) -> Result<Vec<Store::Workflow::Workaround::Type>, String> {

	crate::Model::Fact::Read::Fn(
		"workarounds",

		Store,

		Store::Workflow::Workaround::Read,
	)
}
