//! # Fact::Scan::History: replayable history recursor over the pinned source
//!
//! ## Contract
//!
//! - Declares the leaves: `Revision` and `Receipt` (one revision and one
//!   replay receipt), `TimelineRow` and `Change` (timeline and diff rows),
//!   `Revisions` (`git log`), `Blob` (`git show` + digest), `ReplayText` (one
//!   blob replayed through `Scan::Collect::Fn`), `Replay` (one revision),
//!   `Run` (every revision with a cursor and a blob memo), `Timeline` (first
//!   and last sighting per id) and `Changes` (ids added and removed per
//!   revision).
//! - `MUST` replay with the same `Scan::Collect::Fn` the current-tree pass
//!   uses (default kinds, empty enum table) so a receipt compares with a live
//!   scan (mechanism: `ReplayText::Fn`).
//! - Refuses a git failure with the command's stderr (mechanism: `Result` in
//!   `Revisions::Fn`/`Blob::Fn`).
//!
//! ## Limits
//!
//! - Uses the process `git`; the repository must be a real clone with history
//!   (a shallow checkout yields no revisions for older commits).
//! - Replays one file at a time; a multi-file replay is a caller loop.
//! - The blob is decoded as UTF-8 with lossy replacement.
//!
//! Schema index: `History` declares its child modules.
//!
//! Because: a fact set is a point in time; the history recursor replays the
//! same collector over every revision so additions and removals are measured
//! instead of assumed.

pub mod Blob;

pub mod Change;

pub mod Changes;

pub mod Receipt;

pub mod Replay;

pub mod ReplayText;

pub mod Revision;

pub mod Revisions;

pub mod Run;

pub mod Timeline;

pub mod TimelineRow;
