//! # Bundle::Rolldown: the explicitly selected Rolldown bundler
//!
//! ## Contract
//!
//! - `Struct::Fn() -> Self`: a Rolldown bundler wrapper.
//! - `Struct::Build(&self, &Configuration::Stage::Bundle::Struct) ->
//!   anyhow::Result<Outcome::BundleOutcomeRow>`: maps the bundle configuration
//!   (entries, output directory, file pattern, format, platform, minification,
//!   tree shaking, source maps, target, externals, aliases, defines, banner,
//!   keep-names and chunk splitting) to `Bundler::Options::Struct`, runs
//!   Rolldown, and returns the bundled file list and output directory.
//! - Refuses a Rolldown build or write failure as `anyhow::Error` naming the
//!   entries (mechanism: `Result`).
//! - Refuses an unknown `Format` or `Platform` spelling as `anyhow::Error`
//!   (mechanism: `match` returning `Err`).
//!
//! ## Limits
//!
//! - `Watch` is not implemented through Rolldown's watcher here; a watch
//!   request runs one bundle. The vendored `rolldown` crate declares only the
//!   `testing` and `experimental` features and exposes only
//!   `Bundler::new`/`Bundler::write`; its watcher lives in the separate
//!   `rolldown_watcher`/`rolldown_fs_watcher` crates, which Rest does not
//!   depend on. Rest's `CLI::Run::Build::Watch` owns live watching and falls
//!   back to the dependency-free polling helper
//!   `Compiler::Lifecycle::Watch::Poll` when the native watcher cannot be
//!   created.
//! - `SplitChunks` maps to Rolldown's `code_splitting` gate: true keeps
//!   automatic shared chunks, false inlines dynamic imports into the entry.
//! - `Target` is mapped into Rolldown's transform target, so the emitted
//!   JavaScript is lowered to the configured environment; Rolldown refuses an
//!   unknown target spelling.
//! - `Declarations` is not mapped: this pass emits no declaration files.

pub mod Build;

pub mod New;

#[cfg(test)]
mod Tests;

/// The Rolldown bundler wrapper.
pub struct BundleRolldown;
