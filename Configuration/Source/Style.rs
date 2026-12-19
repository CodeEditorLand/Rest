//! # Style: the CSS compilation provider
//!
//! ## Contract
//!
//! - Declares `Compile` (one stylesheet in, one out) and `Bundle` (one entry
//!   and everything it imports, one out).
//!
//! ## Limits
//!
//! - Nothing at this level: schema index; `Compile` and `Bundle` own the
//!   lightningcss calls and their refusals.
//! - Does not claim a JavaScript or TypeScript module: OXC owns those.
//!
//! Schema index: `Style` declares its child modules.
//!
//! Because: `lightningcss` parses, transforms and prints a stylesheet, so CSS
//! compilation belongs beside the JavaScript provider rather than inside it.

pub mod Compile;

pub mod Bundle;
