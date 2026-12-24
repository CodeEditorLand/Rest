//! # NLS::Replace::Contract::Format_Two: the `localize2` runtime formatter
//!
//! ## Contract
//!
//! - `Const: &str`: the self-contained formatter for one `localize2` call with
//!   a non-literal trailing argument.
//!
//! ## Limits
//!
//! - It is emitted as written; it formats both `value` and `original`.

/// The self-contained formatter for one `localize2` call with a non-literal
/// trailing argument.
pub(crate) const Const:&str = "((m,o,a)=>{const f=s=>a.length===0?s:s.replace(/\\{(\\d+)\\}/g,(x,r)=>{let v=a[+r];return typeof v==\"string\"?v:typeof v==\"number\"||typeof v==\"boolean\"||v==null?v+\"\":x});return { value: f(m), original: f(o) }})";
