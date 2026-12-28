//! # Extension::Manifest: the manifest derivation leaves
//!
//! ## Contract
//!
//! - Declares `Found` (one extension as the manifest records it), `Fn` (derive
//!   and write the manifest), `Scan` (read every extension directory),
//!   `Roots` (the source and output root of one entry). NLS flattening and
//!   placeholder resolution are owned by `Hosted::ExtensionManifest`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one operation.

pub mod Found;

pub mod Fn;

pub mod Roots;

pub mod Scan;
