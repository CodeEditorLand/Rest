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
//!
//! ## What it refuses
//!
//! - A JavaScript or TypeScript module: OXC owns those, and a stylesheet
//!   provider that also claimed them would be a second compiler for one input.
//! - A second CSS parser: `lightningcss` parses, transforms and prints, so
//!   nothing here re-reads a stylesheet to check it.
//!
//! ## Schema index
//!
//! `Style` declares the operation and its two relations, the compile and the
//! bundle.
//!
//! Schema index: `Style` declares its child modules.

pub mod Compile;

pub mod Bundle;
