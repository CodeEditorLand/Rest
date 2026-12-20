//! # Layout::Default: Rest's own product layout
//!
//! ## Contract
//!
//! - `Fn() -> Struct`: the two trees and three directory names Rest itself
//!   builds with, as relative paths.
//! - `Projection`: `../Rest/Target/Store`, beside the tree rather than inside
//!   it.
//! - `Staging`: the sibling directory a build writes before swapping the tree
//!   into place.
//! - `Previous`: the sibling directory where the previous tree waits during the
//!   swap.
//!
//! ## Limits
//!
//! - Every value is relative to the run's working directory (`Element/Rest` for
//!   a build, the crate root for a test); nothing here resolves or validates a
//!   path.
//! - Does not read another Element's `Target`; this is Rest's own product tree
//!   only.
//! - Does not perform the swap or cleanup the `Staging`/`Previous` comments
//!   describe; those directories are named here for the caller that does.
//!
//! Because: `Layout::Struct` is a value, and this is the one Rest supplies for
//! its own product.

use super::Struct;

/// Where Rest's derivations are written down: beside the tree, never inside it.
///
/// Inside would put a derivation into the product's digest, so the tree would
/// change every time the mechanism changed - and the tree's identity would stop
/// meaning "the bytes a consumer runs".
pub const Projection:&str = "../Rest/Target/Store";

/// Where a build writes before it swaps the tree into place.
///
/// A sibling of `Target`, so the final rename stays on one filesystem and is
/// therefore atomic. A killed build leaves this directory half-written and the
/// previous tree untouched.
pub const Staging:&str = "../Rest/Target/Microsoft/VSCode.staging";

/// Where the previous tree waits during the swap.
///
/// The old tree is renamed here before the staging tree takes its place, and is
/// removed once the swap succeeds - so an interrupted swap can always put the
/// previous tree back.
pub const Previous:&str = "../Rest/Target/Microsoft/VSCode.previous";

/// The layout Rest's own product is built with.
pub fn Fn() -> Struct {

	Struct {
		Dependency:"../../Dependency/Microsoft/Dependency/Editor",

		Extension:"extensions",

		Out:"out",

		Source:"src",

		Target:"../Rest/Target/Microsoft/VSCode",
	}
}
