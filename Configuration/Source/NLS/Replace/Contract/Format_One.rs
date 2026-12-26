//! # NLS::Replace::Contract::Format_One: the `localize` runtime formatter
//!
//! ## Contract
//!
//! - `Const: &str`: the self-contained formatter for one `localize` call with a
//!   non-literal trailing argument.
//!
//! ## Limits
//!
//! - It is emitted as written; it does not reproduce the pseudo-localization
//!   arm of `_format` (see `NLS::Replace::Format::Pseudo` for that pure
//!   transform).

/// The self-contained formatter for one `localize` call with a non-literal
/// trailing argument.
pub(crate) const Const:&str = "((m,a)=>a.length===0?m:m.replace(/\\{(\\d+)\\}/g,(x,r)=>{let v=a[+r];return typeof v==\"string\"?v:typeof v==\"number\"||typeof v==\"boolean\"||v==null?v+\"\":x}))";
