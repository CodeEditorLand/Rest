//! # Bundle: multi-file output
//!
//! ## What this is
//!
//! The bundler's entry answer and its relations: the builder that runs a
//! configured mode, the bundle's result, the entry points, the modes and
//! the explicitly selected esbuild fallback.
//!
//! ## Why it exists
//!
//! A bundle is a different question from a single-file compile, and it is
//! asked with the same options shape. Keeping the family together means the
//! mode decides the build in one place, and `Fn` is the only entry a caller
//! needs.
//!
//! ## What it refuses
//!
//! - A Node build by default: the default mode is single-file compilation;
//!   esbuild is `Mode::Enum::Esbuild`, selected by name.
//! - A silent overwrite: every write goes through the builder's one
//!   `OutputDir`.
//! - A second entry point: `Fn` constructs the builder and calls `Build`.

pub mod Builder;

pub mod Entry;

pub mod Esbuild;

pub mod Mode;

pub mod Outcome;

use crate::Configuration;

/// Build the configured bundle.
pub fn Fn(
	Config:Configuration::Bundle::Struct,
) -> anyhow::Result<Outcome::Struct> {
	Builder::Struct::Fn(Config).Build()
}
