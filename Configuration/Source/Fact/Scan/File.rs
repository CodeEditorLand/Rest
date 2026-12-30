//! # Fact::Scan::File: the candidate files one pass reads
//!
//! ## Contract
//!
//! - `Fn(<Root>) -> Vec<(PathBuf, String)>`: every `.ts` or `.tsx` product file
//!   under `<Root>` as a `(path, relative)` pair, in sorted walk order; a test
//!   (`test`, `tests` or `__tests__` segment, or a `*.test.ts` / `*.test.tsx` /
//!   `*.test.mts` name) is skipped because test fixtures are not product facts.
//! - `MUST` normalise path separators in the relative name to `/` (mechanism:
//!   `replace`).
//! - Refuses a non-TypeScript entry: only `ts` and `tsx` extensions are
//!   candidates (mechanism: `match`/`continue`).
//! - Refuses a walk entry error as a panic: a failed entry is skipped
//!   (mechanism: `Take_Ok_Or` + `continue`).
//!
//! ## Limits
//!
//! - Excludes test fixtures by path segment and file name; a test helper that
//!   does not live under a test directory or carry a `.test.` name is still
//!   selected.
//! - A path that cannot be stripped of `<Root>` yields an empty relative name
//!   rather than a panic (mechanism: `|> Default`).
//!
//! Because: the candidate list is collected before the parallel read/parse so
//! the merge can restore walk order and the coverage counts describe one
//! selection.

pub mod Fn;

pub mod Is_Candidate;

pub mod Is_Test;
