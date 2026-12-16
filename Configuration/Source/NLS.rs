//! # NLS: localization extraction, replacement and bundles
//!
//! ## What this is
//!
//! The localization passes: the entries a source declares, the bundle one
//! language receives, the extraction that reads them, the replacement that
//! inlines them, and the metadata VS Code's loader reads.
//!
//! ## Why it exists
//!
//! VS Code marks a localizable string as a call (`localize('key', 'value')`)
//! and resolves the call at build time. The four passes here are the two
//! directions of that resolution, and each is one function so a caller can
//! run exactly the direction it needs.
//!
//! ## What it refuses
//!
//! - A parser: extraction is lexical, so a key inside a comment is not a key
//!   and a key built at run time is not extracted. The AST pass is a later,
//!   separate decision.
//! - A silent language: `Generate` names the language it builds.
//! - A second metadata format: `Metadata` is the only `nls.metadata.json`
//!   producer.
//!
//! Schema index: `NLS` declares the localization passes.

pub mod Bundle;

pub mod Entry;

pub mod Extract;

pub mod Generate;

pub mod Metadata;

pub mod Replace;
