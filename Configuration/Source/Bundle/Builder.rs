//! # Bundle::Builder: the one bundle run
//!
//! ## Contract
//!
//! - `BundleBuilder`: the bundler state (`Config`, `ModuleGraph`, `Processed`).
//! - `Struct::Fn(Configuration::Stage::Bundle::Struct) -> Self`: creates a
//!   builder with the given options.
//! - `Struct::Add(&mut self, Entry::BundleEntryRow)`: adds the entry's source when it
//!   is an entry point and not already listed.
//! - `Struct::Build(&mut self) -> anyhow::Result<Outcome::BundleOutcomeRow>`: creates
//!   `OutputDir` and dispatches on `Config.Mode` (`SingleFile` -> `Single`,
//!   `Bundle`/`Watch` -> `Whole`, `Rolldown` -> `Fallback`).
//! - `Struct::Graph(&self) -> &BBTreeMap<String, Vec<String>>`: the module
//!   graph collected so far.
//! - `Struct::Processed(&self) -> &[String]`: the files the build processed.
//! - `MUST` list only files actually written in the returned outcome.
//! - Refuses a missing `OutputDir` by creating it, and a Rolldown failure by
//!   returning an error from `Fallback` (mechanism: `anyhow::Result`).
//!
//! ## Limits
//!
//! - `Whole` combines the per-entry maps into one concatenated map (and reports
//!   its path) when any entry produced one; `Single` writes per-entry maps and
//!   the Rolldown fallback writes its own.
//! - `Collect` walks the OXC AST for static imports, re-exports, literal
//!   dynamic imports and literal `require()` calls; a computed specifier is not
//!   recorded.
//! - `Shake` drops comment and empty lines only; it is not a real tree shaker.
//! - `Mode::Watch` runs `Whole` once; this layer drives no watcher loop. The
//!   vendored `rolldown` crate exposes no watcher API (`rolldown_watcher` is a
//!   separate crate Rest does not depend on), and Rest's
//!   `CLI::Run::Build::Watch` owns live watching.

pub mod Construct;

pub mod Emit;

pub mod Entry;

pub mod Query;

#[cfg(test)]
mod Tests;

/// Builds bundles from the configured entries.
pub struct BundleBuilder {

	/// The bundler options.
	Config: Configuration::Stage::Bundle::StageBundleRow,

	/// The module graph collected while the entries were read.
	ModuleGraph: BBTreeMap<String, Vec<String>>,

	/// The files the build processed.
	Processed: Vec<String>,
}

use bbtree::unsync::BBTreeMap;

use crate::Configuration;
