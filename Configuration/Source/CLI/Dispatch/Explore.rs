//! # CLI::Dispatch::Explore: the `explore` verb
//!
//! ## What this is
//!
//! Runs the generative exploration over the pinned source tree
//! (`Reach::Explore::Fn`) for the current product's declared entry set.
//!
//! ## Why it exists
//!
//! `reach` measures the compiled tree; `explore` measures the source tree
//! (contexts, typed holes open/closed, entry reach, source SCCs, the stepwise
//! generative sequence). Keeping the verb in its own module leaves the
//! dispatcher a branch over names.
//!
//! ## What it refuses
//!
//! - An undeclared entry set: refused by name, like `reach`.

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
