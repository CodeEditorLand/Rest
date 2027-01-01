//! # Layout::Default::Projection: where Rest's derivations are written down
//!
//! ## Contract
//!
//! - `Const`: `../Rest/Target/Store`, beside the tree rather than inside it.
//!
//! ## Limits
//!
//! - The value is relative to the run's working directory.

/// Where Rest's derivations are written down: beside the tree, never inside it.
///
/// Inside would put a derivation into the product's digest, so the tree would
/// change every time the mechanism changed - and the tree's identity would stop
/// meaning "the bytes a consumer runs".
pub const Const: &str = "../Rest/Target/Store";
