//! # Bundler: one Rolldown bundling call for Rest
//!
//! ## Contract
//!
//! - `Options::BundlerOptionsRow`: one bundle request - entries, output file or
//!   directory, format, platform, minification, tree shaking, externals, source
//!   maps, aliases, entry file names, defines, banner, keep-names and code
//!   splitting.
//! - `Run::Fn(Options::BundlerOptionsRow) -> Result<(), String>`: builds a
//!   `rolldown::Bundler` from the options and writes the bundle; an unchanged
//!   bundle identity with a verified dependency closure and outputs is a cache
//!   hit, a missing or altered output is restored from the verified archive,
//!   and any other state runs Rolldown and records the result through `Cache`
//!   (shared Rest build cache owner); refuses a Rolldown build or write error
//!   as `Err` (mechanism: `Result`).
//! - `Build::Fn(Land, Entry, Out, Bundle, Wind) -> Result<(), String>`: the
//!   live and tree-build entry point - `Bundle = true` bundles `Entry` into
//!   `Out` as an IIFE with `@codeeditorland/wind` aliased to `Wind`; `Bundle =
//!   false` transpiles the single file with OXC (`Transpile::Fn`).
//! - `MUST` resolve `@codeeditorland/wind` to the Wind root when bundling a
//!   shell polyfill (mechanism: `ResolveOptions.alias`).
//!
//! ## Limits
//!
//! - One call per build; no watch or incremental API is exposed here.
//! - `Run::Fn` blocks the calling thread while Rolldown writes (Rest's callers
//!   are synchronous tree/live phases).
//! - The skip cache is content-addressed by `Cache::Identity`; see `Cache` for
//!   the recorded dependency closure and verification rules.

/// One Rolldown bundle request.
pub mod Options;

/// Run one Rolldown bundle.
pub mod Run;

/// Content-addressed skip cache for one Rolldown bundle.
pub mod Cache;

/// Match an external pattern against a module specifier.
pub mod Match_Pattern;

/// Compile or bundle one entry: bundle with Rolldown when `Bundle`, else
/// transpile the single file with OXC.
pub mod Build;
