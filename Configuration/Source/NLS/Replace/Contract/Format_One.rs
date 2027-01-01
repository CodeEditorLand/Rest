//! # NLS::Replace::Contract::Format_One: the `localize` runtime formatter
//!
//! ## Contract
//!
//! - `Const: &str`: the self-contained formatter for one `localize` call with a
//!   non-literal trailing argument, authored in the sibling `Format_One.js` and
//!   embedded verbatim by Cargo.
//!
//! ## Limits
//!
//! - It is emitted as written; it does not reproduce the pseudo-localization
//!   arm of `_format` (see `NLS::Replace::Format::Pseudo` for that pure
//!   transform).

/// The self-contained formatter for one `localize` call with a non-literal
/// trailing argument, embedded from `Format_One.js`.
pub(crate) const Const: &str = include_str!("Format_One.js");
