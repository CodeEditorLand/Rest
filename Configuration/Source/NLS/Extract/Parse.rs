//! # NLS::Extract::Parse: the call, key and literal readers
//!
//! ## Contract
//!
//! - `Callee(<Expression>) -> Option<String>`: the called name, when it is
//!   `localize`, `localize2` or `nls.<those>`.
//! - `Key_Of(<Argument>) -> Option<Key>`: the key of a localization call: a
//!   string literal, or an object literal with a string-literal `key` property.
//! - `Literal(<Argument>) -> Option<String>`: the value of a string-literal
//!   argument.
//!
//! ## Limits
//!
//! - Only literal forms are recognised; computed keys and non-literal messages
//!   are refused.

pub mod Callee;

pub mod Key_Of;

pub mod Literal;
