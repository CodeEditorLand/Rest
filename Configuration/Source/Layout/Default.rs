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
//! Because: `Layout::RestLayoutRow` is a value, and this is the one Rest
//! supplies for its own product.

pub mod Fn;

pub mod Previous;

pub mod Projection;

pub mod Staging;
