//! # Model::Plan::Read::Proxies: the proxies rows from the store or generated tree
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Store::Contract::Proxy::Type>, String>`: reads
//!   the `proxies` rows from the store when `Knowledge.redb` exists, else the
//!   generated `Generated/Fact/proxies.json` table.
//!
//! ## Limits
//!
//! - A missing tree reads as an empty row set.

/// Store-or-generated-tree reader for the `proxies` table.
pub(crate) fn Fn(
	Store:&std::path::Path,
) -> Result<Vec<Store::Contract::Proxy::Type>, String> {

	crate::Model::Fact::Read::Fn("proxies", Store, Store::Contract::Proxy::Read)
}
