//! # NLS::Replace::Format: the `_format` placeholder helpers
//!
//! ## Contract
//!
//! - `Format_Message(<Message>, <Args>) -> String`: the `_format` result for
//!   literal trailing arguments.
//! - `Static_Argument(<Argument>) -> Option<String>`: the string `_format`
//!   substitutes for one literal trailing argument, or `None` when the argument
//!   is not a literal.
//! - `Number_Text(<Value>) -> Option<String>`: a number as JavaScript's
//!   `String(value)` renders it, including the exponent form for magnitudes
//!   outside `1e-6..1e21`.
//! - `Escape(<Value>) -> String`: escape a value for a single-quoted JavaScript
//!   string literal.
//! - `Pseudo(<Message>) -> String`: the `_format` pseudo-localization transform
//!   (double lowercase `aouei`, wrap in fullwidth brackets).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Escape;

pub mod Format_Message;

pub mod Number_Text;

pub mod Pseudo;

pub mod Static_Argument;
