//! # CLI::Path::Parallel: the walk built concurrently
//!
//! ## Contract
//!
//! - `Fn(Entry: Entry::PathEntryRow) -> Result<(), String>`: matches entries
//!   whose joined path ends with `Pattern` when it is a plain suffix, or
//!   against the glob it spells when it carries glob metacharacters (`*`, `?`,
//!   `[`, `{`), builds each matched file concurrently with at most `Workers` in
//!   flight, prints a failed build to standard error, and passes successes to
//!   `Summary::Fn`.
//! - Refuses an invalid glob pattern: returns `Err` with the pattern and glob
//!   error (mechanism: `Result`).
//! - Refuses an entry that produced no file: it is not counted in the summary
//!   (mechanism: `Built.is_empty()` check).
//! - `MUST` bound fan-out to `Workers` (mechanism:
//!   `buffer_unordered(Workers())`).
//!
//! ## Limits
//!
//! - Each `Build::Fn` compiles one file with the default compiler options; the
//!   `compile` verb is the one that takes explicit flags.
//! - `Workers` resolves the Compiler workload through
//!   `Hosted::Execution::Worker` with the typed `REST_WORKERS` override: the
//!   memory-aware adaptive default bounded by CPU parallelism and available
//!   memory, or a positive override clamped to CPU parallelism.

pub mod Fn;

pub mod Glob_Pattern;

pub mod Workers;
