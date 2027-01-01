//! # Model::Plan::Read::Proxies: the proxies rows from the typed redb store
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Store::Contract::Proxy::Type>, String>`: reads
//!   the `proxies` rows through the typed `Store::Contract::Proxy::Read` family
//!   reader from `Knowledge.redb`; never from a generated JSON table.
//!
//! ## Limits
//!
//! - A missing store surfaces the shared reader's error; callers that choose a
//!   default collapse it to an empty row set.

/// Typed-store reader for the `proxies` table.
pub(crate) fn Fn(
	Store: &std::path::Path,
) -> Result<Vec<Store::Contract::Proxy::Type>, String> {
	crate::Model::Fact::Read::Fn("proxies", Store, Store::Contract::Proxy::Read)
}
