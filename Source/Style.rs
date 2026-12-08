//! # Style: the CSS compilation provider
//!
//! ## What this is
//!
//! The stylesheet half of Rest's compilation surface, which OXC cannot cover.
//!
//! ## Why it exists
//!
//! OXC parses JavaScript and TypeScript. A stylesheet needs its own parser,
//! transformer and printer, and `lightningcss` provides all three in Rust - so
//! CSS compilation belongs beside the JavaScript provider rather than inside
//! it.

pub mod Compile;

pub mod Bundle;
