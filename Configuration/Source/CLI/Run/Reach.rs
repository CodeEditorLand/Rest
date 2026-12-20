//! # CLI::Run::Reach: the `Reach` verb
//!
//! ## Contract
//!
//! - `Fn() -> anyhow::Result<()>`: reports how much of the pinned tree the
//!   product's declared entries reach through `Reach::Fn` with
//!   `Layout::Default::Fn()`.
//! - Refuses a reach error (mechanism: `anyhow::Result`).
//!
//! ## Limits
//!
//! - It reports the declared entry set only; it does not compile the tree.

/// Run `reach`: the declared entry set of the current product.
pub fn Fn() -> anyhow::Result<()> {

	let Flavor = crate::Server::Product();

	crate::Reach::Fn(&crate::Layout::Default::Fn(), Flavor.Entries())
}
