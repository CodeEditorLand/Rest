//! # Reach::Explore: the generative exploration over the pinned source
//!
//! ## Contract
//!
//! - `Output::Render::Fn(Paths: &Layout::RestLayoutRow, Entries: &[&str]) ->
//!   Result<String>`: builds the import graph of the pinned
//!   `Paths.Dependency/src/vs` TypeScript tree (prod files only) and renders
//!   the report with header, digest and body.
//! - `Output::Fn::Fn(Paths: &Layout::RestLayoutRow, Entries: &[&str]) -> Result<()>`:
//!   prints the report lines and writes `Model/Explore.md` through
//!   `Projective::File::Write::Fn` when the bytes differ.
//! - `MUST` exclude `.test.ts`, `/test/` and `test/` paths (mechanism:
//!   suffix/contains/prefix checks in `Topology::Build::Fn`).
//! - `MUST` classify a specifier as inside, Node builtin or package hole and
//!   count each in `Open_Inside`/`Open_Node`/`Open_Pkg` (mechanism: `match` in
//!   `Topology::Build::Fn`).
//! - Refuses a missing source base: returns `Err` naming the path (mechanism:
//!   `anyhow::bail!` in `Topology::Build::Fn`).
//!
//! ## Limits
//!
//! - Does not validate `<Entries>`: an entry that resolves to no file is
//!   ignored (`filter_map`), not refused.
//! - A file that fails to read is treated as empty; non-literal dynamic imports
//!   are not followed.
//! - A failed `Projective::File::Write::Fn` prints to stderr and
//!   `Output::Fn::Fn` still returns `Ok(())`.
//! - The classification lists (builtins, contexts, topics) are fixed in the
//!   `Classify` leaves; they are not loaded from the store.
//!
//! Cohesive mechanism: `Render`, `Fn`, the classifiers and the graph/report
//! helpers share one graph build and one report; splitting would break the
//! single exploration pass.
//!
//! Because: deriving the source-tree exploration from the same OXC walk
//! keeps the answer measured rather than estimated.

/// The builtin, context and topic classification lists.
pub mod Classify;

/// The import graph, its resolver and reachability.
pub mod Topology;

/// The measurements over the import graph.
pub mod Measure;

/// The exploration report and its writer.
pub mod Output;
