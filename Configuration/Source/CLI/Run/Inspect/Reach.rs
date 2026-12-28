//! # CLI::Run::Inspect::Reach: the `Reach` verb
//!
//! ## Contract
//!
//! - `Fn() -> anyhow::Result<()>`: reports how much of the pinned tree the
//!   product's declared entries reach through `Reach::Query::Fn::Fn` with
//!   `Layout::Default::Fn::Fn()`.
//! - Refuses a reach error (mechanism: `anyhow::Result`).
//!
//! ## Limits
//!
//! - It reports the declared entry set only; it does not compile the tree.

/// Run `reach`: the declared entry set of the current product.
pub fn Fn() -> anyhow::Result<()> {

	let Flavor = crate::Server::Gate::Product::Fn();

	crate::Reach::Query::Fn::Fn(
		&crate::Layout::Default::Fn::Fn(),

		Flavor.Entries(),
	)
}
