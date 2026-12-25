//! # Bundle::Rolldown: the explicitly selected Rolldown bundler
//!
//! ## Contract
//!
//! - `Struct::Fn() -> Self`: a Rolldown bundler wrapper.
//! - `Struct::Build(&self, &Configuration::Stage::Bundle::Struct) ->
//!   anyhow::Result<Outcome::Struct>`: maps the bundle configuration (entries,
//!   output directory, file pattern, format, platform, minification, tree
//!   shaking, source maps, externals, aliases, defines, banner, keep-names and
//!   chunk splitting) to `Bundler::Options::Struct`, runs Rolldown, and returns
//!   the bundled file list and output directory.
//! - Refuses a Rolldown build or write failure as `anyhow::Error` naming the
//!   entries (mechanism: `Result`).
//! - Refuses an unknown `Format` or `Platform` spelling as `anyhow::Error`
//!   (mechanism: `match` returning `Err`).
//!
//! ## Limits
//!
//! - `Watch` is not implemented through Rolldown's watcher here; a watch
//!   request runs one bundle. The vendored `rolldown` crate exposes only
//!   `Bundler::new`/`Bundler::write`; its watcher lives in the separate
//!   `rolldown_watcher`/`rolldown_fs_watcher` crates, which Rest does not
//!   depend on. Rest's `CLI::Run::Build::Watch` owns live watching.
//! - `SplitChunks` maps to Rolldown's `code_splitting` gate: true keeps
//!   automatic shared chunks, false inlines dynamic imports into the entry.
//! - `Target` and `Declarations` are not mapped: `Bundler::Options::Struct` has
//!   no target field, and this pass emits no declaration files.

pub mod Build;

pub mod New;

/// The Rolldown bundler wrapper.
pub struct Struct;
