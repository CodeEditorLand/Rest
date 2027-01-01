//! # Layout::Default::Previous: where the previous tree waits
//!
//! ## Contract
//!
//! - `Const`: the sibling directory where the previous tree waits during the
//!   swap.
//!
//! ## Limits
//!
//! - The value is relative to the run's working directory.

/// Where the previous tree waits during the swap.
///
/// The old tree is renamed here before the staging tree takes its place, and is
/// removed once the swap succeeds - so an interrupted swap can always put the
/// previous tree back.
pub const Const: &str = "../Rest/Target/Microsoft/VSCode.previous";
