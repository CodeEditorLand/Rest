//! # Extension::Catalog: derive the built-in extension rows from the pinned manifests
//!
//! ## Contract
//!
//! - `Outcome`: the derived extension `Rows`, contribution `Surfaces`,
//!   `Scanned` directory count and `Skipped` manifest count.
//! - `Fn(&Layout::RestLayoutRow) -> Outcome`: scans `extensions/*/package.json` under
//!   the pinned dependency root and produces one extension row per manifest
//!   plus its contribution surfaces; returns an empty `Outcome` when the root
//!   cannot be read.
//! - `Write(&Path, &Outcome) -> Result<usize, String>`: writes the rows into
//!   the store's `extensions` projection with the scanned and skipped counts.
//! - `Shared(&Layout::RestLayoutRow) -> Vec<(String, String)>`: reads the pinned
//!   `package.json` `npm:` aliases as `(package, placed name)`, keeping only
//!   the leaf of an alias chain, sorted.
//! - `Dependency_Names(&[Store::Interface::Extension::Type], &[String]) ->
//!   Vec<String>`: the distinct package names the non-excluded rows depend on,
//!   sorted.
//! - Refuses a directory without a readable or parseable `package.json` by
//!   counting it as skipped, never guessing (mechanism: `Option`/`Skipped`).
//! - Refuses a store write error with the store's message (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - A missing or unreadable dependency root yields an empty `Outcome` rather
//!   than an error.
//! - `Shared` yields no aliases when the pinned `package.json` is missing or
//!   unparseable.
//! - `Fn` skips hidden directories and `node_modules`.
//!
//! Because: the built-in extension list and its packages are knowledge about
//! the pinned source, so deriving them once lets the compile, placement and
//! gate steps read one answer.

pub mod Dependencies_Of;

pub mod Dependency_Names;

pub mod Fn;

pub mod Outcome;

pub mod Shared;

pub mod Write;
