//! # Bundle::Manifest::Hash: lowercase SHA-256 hex helpers
//!
//! ## Contract
//!
//! - Declares `Bytes` (lowercase SHA-256 hex of bytes) and `File` (the byte
//!   length and lowercase SHA-256 hex of one file).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one digest.

pub mod Bytes;

pub mod File;
