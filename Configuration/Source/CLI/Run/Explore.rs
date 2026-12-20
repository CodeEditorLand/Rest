//! # CLI::Dispatch::Explore: the `explore` verb
//!
//! ## Contract
//!
//! - `Fn() -> anyhow::Result<()>`: runs the generative exploration of the
//!   pinned source (`Reach::Explore::Fn`) for the current product's declared
//!   entry set.
//! - `MUST` refuse a product with no declared entry set by printing a refusal
//!   naming the product and returning `Ok` (mechanism: `match` on `Entries`).
//! - Refuses an exploration error (mechanism: `anyhow::Result`).
//!
//! ## Limits
//!
//! - It measures the source tree, not the compiled tree (`reach` does that).

/// Run `explore`: the generative exploration of the pinned source.
pub fn Fn() -> anyhow::Result<()> {
	let Flavor = crate::Server::Product();

	match Flavor.Entries() {
		Some(Entries) => {
			crate::Reach::Explore::Fn(&crate::Layout::Default::Fn(), Entries)
		},

		None => {
			eprintln!(
				"refused\texplore has no entry set for Product={} (declared, \
				 not implemented)",
				Flavor.As_str()
			);

			Ok(())
		},
	}
}
