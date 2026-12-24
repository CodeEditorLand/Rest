//! # Bundle::Builder::Query: what the builder collected
//!
//! ## Contract
//!
//! - Declares `Graph` (the module graph), `Processed` (the processed files) and
//!   `Digest` (the entry-list digest).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one query.

pub mod Digest;

pub mod Graph;

pub mod Processed;
