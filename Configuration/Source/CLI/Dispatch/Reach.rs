//! # CLI::Dispatch::Reach: the `reach` verb
//!
//! ## Contract
//!
//! - `Fn() -> anyhow::Result<()>`: reports how much of the pinned tree the
//!   product's declared entries reach through `Reach::Fn` with
//!   `Layout::Default::Fn()`.
//! - `MUST` refuse a product with no declared entry set by printing a refusal
//!   naming the product and returning `Ok` (mechanism: `match` on `Entries`).
//! - Refuses a reach error (mechanism: `anyhow::Result`).
//!
//! ## Limits
//!
//! - It reports the declared entry set only; it does not compile the tree.

/// Run `reach`: the declared entry set of the current product.
pub fn Fn() -> anyhow::Result<()> {
	let Flavor = crate::Server::Product();

	match Flavor.Entries() {
		Some(Entries) => {
			crate::Reach::Fn(&crate::Layout::Default::Fn(), Entries)
		},

		None => {
			eprintln!(
				"refused\treach has no entry set for Product={} (declared, \
				 not implemented)",
				Flavor.As_str()
			);

			Ok(())
		},
	}
}
