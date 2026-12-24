//! # Extension::Manifest: the manifest derivation leaves
//!
//! ## Contract
//!
//! - Declares `Found` (one extension as the manifest records it), `Fn` (derive
//!   and write the manifest), `Scan` (read every extension directory),
//!   `Messages` (flatten `package.nls.json`), `Resolve` (replace `%key%` values)
//!   and `Roots` (the source and output root of one entry).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one operation.

pub mod Found;

pub mod Fn;

pub mod Messages;

pub mod Resolve;

pub mod Roots;

pub mod Scan;
