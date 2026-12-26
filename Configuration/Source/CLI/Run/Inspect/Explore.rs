//! # CLI::Run::Inspect::Explore: the `Explore` verb
//!
//! ## Contract
//!
//! - `Fn() -> anyhow::Result<()>`: runs the generative exploration of the
//!   pinned source (`Reach::Explore::Output::Fn::Fn`) for the current product's
//!   declared entry set.
//! - Refuses an exploration error (mechanism: `anyhow::Result`).
//!
//! ## Limits
//!
//! - It measures the source tree, not the compiled tree (`reach` does that).

/// Run `explore`: the generative exploration of the pinned source.
pub fn Fn() -> anyhow::Result<()> {

	let Flavor = crate::Server::Gate::Product::Fn();

	crate::Reach::Explore::Output::Fn::Fn(
		&crate::Layout::Default::Fn::Fn(),

		Flavor.Entries(),
	)
}
