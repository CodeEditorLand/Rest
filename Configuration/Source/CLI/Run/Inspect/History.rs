//! # CLI::Run::Inspect::History: the `History` verb
//!
//! ## Contract
//!
//! - `Fn(Path, Out, Cursor, GitRoot, JSON) -> anyhow::Result<()>`: resolves the
//!   defaults, runs `Fact::Scan::History::Replay::Run::Fn` over the pinned
//!   Editor's history for the repo-relative `Path` (normalised to `/`
//!   separators), and prints one line per replayed receipt plus a summary, or
//!   with `JSON` the receipts, timeline and changes as JSON.
//! - `MUST` default `GitRoot` to `Layout::Default::Fn().Dependency` (the pinned
//!   Editor tree), `Out` to `Target/History/<slug>.jsonl` and `Cursor` to
//!   `<Out>.cursor`, where `<slug>` is `Path` with `/` -> `_` and its extension
//!   stripped (mechanism: explicit resolution before the call).
//! - `MUST` read every receipt already in `Out` when building the timeline and
//!   change points, so a resumed run reports the full history while the
//!   replayed count stays this run's (mechanism: JSONL read after `Run`).
//! - `MUST` print `Receipts`, `Timeline` and `Changes` keys for `JSON` and only
//!   the human summary otherwise (mechanism: `match` on `JSON`).
//! - `MUST` treat `Out` (JSONL receipts) and `Cursor` (resumable record) as the
//!   verb's external contract: `Replay::Run::Fn` validates the cursor schema
//!   and refuses a malformed or unknown-revision cursor, and `Read::Fn`
//!   validates every receipt line before building the reports.
//! - Refuses a `Run` or receipt-read error by returning it (mechanism:
//!   `anyhow::Result`).
//!
//! ## Limits
//!
//! - Replays one file per invocation; a multi-file replay is a caller loop.
//! - Reads the real repository with the process `git`.
//!
//! Because: the history recursor is useful from a shell without writing code,
//! and a resumable cursor makes a long replay restartable.

pub mod Fn;

pub mod Read;

pub mod Short;

pub mod Slug;
