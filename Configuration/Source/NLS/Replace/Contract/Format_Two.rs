//! # NLS::Replace::Contract::Format_Two: the `localize2` runtime formatter
//!
//! ## Contract
//!
//! - `Const: &str`: the self-contained formatter for one `localize2` call with
//!   a non-literal trailing argument, authored in the sibling `Format_Two.js`
//!   and embedded verbatim by Cargo.
//!
//! ## Limits
//!
//! - It is emitted as written; it formats both `value` and `original`.

/// The self-contained formatter for one `localize2` call with a non-literal
/// trailing argument, embedded from `Format_Two.js`.
pub(crate) const Const: &str = include_str!("Format_Two.js");
