//! # Layout::Default::Staging: where a build writes before the swap
//!
//! ## Contract
//!
//! - `Const`: the sibling directory a build writes before swapping the tree
//!   into place.
//!
//! ## Limits
//!
//! - The value is relative to the run's working directory.

/// Where a build writes before it swaps the tree into place.
///
/// A sibling of `Target`, so the final rename stays on one filesystem and is
/// therefore atomic. A killed build leaves this directory half-written and the
/// previous tree untouched.
pub const Const: &str = "../Rest/Target/Microsoft/VSCode.staging";
