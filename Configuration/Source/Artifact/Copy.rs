//! # Artifact::Copy: one file or one tree copied to its destination
//!
//! ## Contract
//!
//! - `Step`: what one copy step did (`Published`, `Unchanged`, `Conflict`,
//!   `Refused`).
//! - `NeedsCopy(&Path, &Path) -> bool`: whether the destination is absent, a
//!   different size, or older than the source; directories always need it.
//! - `One(&Path, &Path, bool) -> Step`: copies one file, creating its parent
//!   directory; returns `Unchanged` when `NeedsCopy` is false and `Conflict`
//!   when the destination exists and `Force` is false.
//! - `Tree(&Path, &Path, bool, &[String]) -> Step`: walks the source tree,
//!   skips entries matching a declared exclusion, creates the directories, and
//!   copies files in parallel, folding results in walk order.
//! - `MUST` report the same first conflict or refusal a sequential pass would
//!   have reported.
//! - Refuses an I/O failure with `Step::Refused` and the cause (mechanism:
//!   `Result` matched into `Step`).
//!
//! ## Limits
//!
//! - Freshness by size and time (`NeedsCopy`) is a fast path, not proof of
//!   content identity.
//! - Exclusions are declared patterns, not glob expressions: a plain string
//!   matches as a substring of the relative path, `*.ext` matches a file
//!   suffix, and `name/` matches one path segment (a directory or file named
//!   `name` at any depth).

pub mod Excluded;

pub mod NeedsCopy;

pub mod One;

pub mod Step;

pub mod Tree;
