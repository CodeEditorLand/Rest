//! # Test::Gate::Exclude: what the test compile still skips
//!
//! ## Contract
//!
//! - `Fn() -> Vec<&'static str>`: the product exclusion list
//!   (`Server::Gate::Exclude::Const`) without the `/test/` fragment —
//!   `node_modules` and `.d.ts` remain.
//!
//! ## Limits
//!
//! - Fragments are matched as substrings of the slash-normalised full path by
//!   the compiler walk and by `Server::Carry::Fn`, the same rule the product
//!   compile uses. A `node_modules` directory anywhere or any `.d.ts` file is
//!   skipped; everything else in a selected test root is compiled or carried.
//!
//! Because: the product gate excludes `/test/` at every seam. The test stage
//! is the single opt-in place that lifts exactly that fragment, and it must
//! not lift `node_modules` or declarations with it — so it derives from the
//! product list instead of restating one.

/// The product exclusions minus `/test/`.
pub fn Fn() -> Vec<&'static str> {

	crate::Server::Gate::Exclude::Const
		.iter()
		.copied()
		.filter(|Each| *Each != "/test/")
		.collect()
}
