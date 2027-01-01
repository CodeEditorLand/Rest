//! # Sequential: side-effect imports as a sequential loader
//!
//! ## Contract
//!
//! - `Fn::Fn(Text: &str, Bundled: bool) ->
//!   Result<Outcome::SequentialOutcomeEnum, Vec<String>>`: returns `Unchanged`
//!   when `<Bundled>` is true or `<Text>` declares no side-effect imports;
//!   otherwise returns `Rewritten` with the loader from
//!   `Rewrite::Shapes::Program::Worker::Sequential_Loader_For::Fn` over the
//!   side-effect import specifiers.
//! - `Selected::Fn(Selections: &[Selection::SequentialSelectionRow], Module:
//!   &str, Text: &str, Bundled: bool) ->
//!   Option<Result<Outcome::SequentialOutcomeEnum, Vec<String>>>`: `None` when
//!   `<Module>` matches no selection exactly or by a `/<Module>` suffix;
//!   otherwise `Some(Fn::Fn(...))`. `Selection::SequentialSelectionRow.Entry`
//!   and `Selection::SequentialSelectionRow.Module` are owned text so a store
//!   resolver can build them.
//! - `Witness::Fn() -> Vec<Selection::SequentialSelectionRow>`: the one
//!   selection kept as a differential witness.
//! - `MUST` parse with `SourceType::unambiguous()` and return parse diagnostics
//!   as `Err(Vec<String>)` (mechanism: `Result`/`match`).
//! - Refuses a bundled product: `Unchanged`, because the rewrite would defeat
//!   the bundler's static analysis (mechanism: `match` on `Bundled`).
//! - Refuses a module with no side-effect imports: `Unchanged`, because there
//!   is no loader to build (mechanism: `Imports.is_empty()` match).
//!
//! ## Limits
//!
//! - `Fn::Fn` collects only side-effect import declarations and ignores other
//!   statements; it does not require the whole body to be imports.
//! - The generated loader comes from `Sequential/Loader.ts`; it preloads every
//!   top-level module in parallel, awaits each import in order, logs progress,
//!   registers `UserDataInitializationService` and re-exports `main` from
//!   `./electron-browser/desktop.main.js`.
//! - `Fn::Fn` never returns `Outcome::SequentialOutcomeEnum::Refused`; parse
//!   failures are `Err` diagnostics.
//! - `Selection::SequentialSelectionRow.Entry` and
//!   `Selection::SequentialSelectionRow.Module` are owned `String`s so a
//!   resolver can build them; a `Sequential` Freeze row resolves these
//!   selections from the store through `Server::Product::Sequential_Row::Fn`.
//!
//! Implementation detail: the generated program is derived from the import
//! list, not copied from a hand-written file.
//! `Selection::SequentialSelectionRow.Entry` is metadata for callers; `Fn::Fn`
//! does not read it.
//!
//! Because: static imports serialise on the main thread and throttle hard past
//! roughly a thousand; sequential dynamic imports surface per-module failures.

/// The first line of the generated loader.
pub mod Marker;

/// What one rewrite did.
pub mod Outcome;

/// One selected entry module, named by what it is rather than by its path.
pub mod Selection;

/// The one historic selection, kept as a differential witness.
pub mod Witness;

/// Replace the loader for the entry a selection names, if it owns this module.
pub mod Selected;

/// Replace the side-effect imports with a sequential loader.
pub mod Fn;

/// The loader program for one import list.
pub mod Loader;
