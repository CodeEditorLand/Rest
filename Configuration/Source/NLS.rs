//! # NLS: localization extraction, replacement and bundles
//!
//! ## Contract
//!
//! - Declares the localization modules: `Bundle`, `Entry`, `Extract`,
//!   `Generate`, `Metadata` and `Replace`.
//!
//! ## Limits
//!
//! - Nothing at this level: schema index; the child modules own the
//!   localization passes and their refusals.
//!
//! Schema index: `NLS` declares the localization passes.

pub mod Bundle;

pub mod Entry;

pub mod Extract;

pub mod Generate;

pub mod Metadata;

pub mod Replace;
