//! # Reach: what the tree actually reaches from an entry
//!
//! ## Contract
//!
//! - `Query::Reachable::Fn(Base: &Path, Roots: &[&str]) -> (BBTreeSet<PathBuf>,
//!   usize)`: walks compiled modules from `<Roots>` under `<Base>` through
//!   relative import/export specifiers and returns the reachable paths and the
//!   count of relative specifiers that resolved nowhere.
//! - `Query::Fn::Fn(Paths: &Layout::RestLayoutRow, Entries: &[&str]) -> Result<()>`:
//!   prints the reachable module and byte totals under
//!   `Paths.Target/Paths.Out`.
//! - `Query::Cost::Fn(Feature: &[&str], Paths: &Layout::RestLayoutRow, Entries:
//!   &[&str]) -> Result<()>`: prints the modules and MB lost when `<Feature>`
//!   entries are removed from `<Entries>`.
//! - `Specifiers::Fn(Text: &str, File: &Path) -> Vec<String>`: collects static
//!   `import`, `export ... from`, dynamic `import()` and `require`/
//!   `importAMDNodeModule` specifiers from the OXC AST.
//! - `Query::Packages::Fn(Base: &Path, Roots: &[(&str, &str)]) ->
//!   BBTreeMap<String, BBTreeSet<String>>`: walks each `(side, entry)` root
//!   with `Query::Reachable::Fn` and records every bare specifier's package
//!   name with the sides that reach it - the curation record for which side
//!   needs which package.
//! - `MUST` count only relative specifiers as unresolved graph holes; bare
//!   specifiers are packages, not holes (mechanism: `starts_with('.')`).
//! - `MUST NOT` estimate counts; they are measured from the files.
//!
//! ## Limits
//!
//! - Dynamic `import()` is followed only for a string-literal argument;
//!   computed specifiers are not seen.
//! - An unreadable file is treated as having no imports, and its metadata
//!   length is counted as zero.
//! - Bare specifiers are not resolved into packages or `node_modules`.
//! - `Query::Fn` and `Query::Cost` always return `Ok(())`; failures are not
//!   reported as errors.
//!
//! Cohesive mechanism: `Reachable`, `Cost`, `Fn`, `Specifiers`, `Resolve`,
//! `Normalise` and `Collector` share one AST specifier walk and resolver; the
//! `Explore` module owns the source-tree exploration report.
//!
//! Because: reachability answers how much of the compiled tree the entries
//! reach without a bundler, package manager or change to the emitted bytes.

/// What the compiled tree reaches and what it costs.
pub mod Query;

/// Every module specifier in one file.
pub mod Specifiers;

/// The specifier collector and path resolution.
pub mod Support;

/// The generative exploration over the pinned source.
pub mod Explore;
