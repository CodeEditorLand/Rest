//! # Fact::Scan: one OXC pass over the upstream source for every fact
//!
//! ## Contract
//!
//! - `Run::Fn(<Paths>) -> anyhow::Result<Outcome::ScanOutcomeRow>`: derives
//!   every fact from one walk of the upstream source with the default fact
//!   kinds.
//! - `Run::With(<Paths>, <Kinds>) -> anyhow::Result<Outcome::ScanOutcomeRow>`:
//!   the same walk with the given declared kinds plus any promoted from the
//!   store.
//! - `Outcome`: every derived record family plus `Matched`, `Scanned` and
//!   `Skipped` coverage counts.
//! - `MUST` read each candidate file's text at most once when it is read and
//!   share that text between the enum pre-pass and the per-file collectors, so
//!   every collector sees the same enum table (mechanism: `Source` read in
//!   `With`, `Enums::Scan`); an unchanged file whose per-file index entry
//!   matches its metadata and whose cached records are valid is neither read,
//!   hashed nor parsed.
//! - Refuses a file that does not parse as a guess: it is counted in `Skipped`,
//!   not scanned (mechanism: `Partial::ScanPartial` flag).
//! - `MUST` merge per-file results in walk order, so record lists keep the
//!   order a sequential pass produced (mechanism: ordered `Vec` fold in
//!   `Merge::Fn`).
//! - `Run::With::Configured` adds the per-file cache (`Cache`, on by default
//!   and disabled by a false `LAND_FACT_CACHE`), the parallel per-file symbol
//!   pre-pass (`Symbols`) and typed scan counters (`Hosted::FactScan::Stats`)
//!   without changing the outcome tables: a missing, corrupt or stale record is
//!   a miss, and the cache directory is never the fact tree.
//!
//! ## Limits
//!
//! - On the default uncached path a file whose text mentions `enum ` is parsed
//!   once in the symbol pre-pass and once in `Collect::Fn`, because the
//!   cross-file table must be complete before any per-file collector runs and
//!   an OXC `Program` borrows its allocator, so the AST cannot cross that
//!   barrier without a larger refactor. A cache-enabled cold run parses such a
//!   file once for both the symbol pre-pass and the collector, and a warm run
//!   not at all. Every candidate file whose text is needed is read from disk
//!   once; a matching index entry with valid cached records skips reading,
//!   hashing and parsing.
//! - Test fixtures are excluded by `File::Fn` by path segment and file name; a
//!   test helper outside a test directory or without a `.test.` name is still
//!   selected.
//! - Does not validate or repair a parse error; a skipped file contributes no
//!   records.
//!
//! Because: each fact once had its own walk, read, hash and parse of the whole
//! tree; one read per file feeds both the enum pre-pass and every collector's
//! AST walk.

pub mod Collect;

pub mod Cache;

pub mod File;

pub mod History;

pub mod Merge;

pub mod Outcome;

pub mod Partial;

pub mod Run;

pub mod Symbols;
