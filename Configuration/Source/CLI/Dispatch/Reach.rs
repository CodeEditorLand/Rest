//! # CLI::Dispatch::Reach: the `reach` verb
//!
//! ## What this is
//!
//! Reports how much of the pinned tree the product's declared entries reach:
//! the entry set comes from the `Product` flavour, and the walk is
//! `Reach::Fn`.
//!
//! ## Why it exists
//!
//! A flavour that declares no entry set is a real state (declared, not
//! implemented) and must be refused by name rather than walked as an empty
//! set. Keeping the verb in its own module means the dispatcher stays a
//! branch over names, not a home for each verb's body.
//!
//! ## What it refuses
//!
//! - An undeclared entry set walked as empty: it prints the refusal naming the
//!   flavour.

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
