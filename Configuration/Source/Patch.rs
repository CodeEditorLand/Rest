//! # Patch: validated range edits on one source revision
//!
//! ## Contract
//!
//! - `Fn::Fn(Source: &str, Edits: &[Edit::Struct]) -> Result<String,
//!   Refusal::Enum>`: applies an ordered, non-overlapping set of byte-span
//!   edits to `<Source>` and returns the new text, or refuses the whole set.
//! - `Edit::Struct`: `Start`, `End`, `Expected` and `Replacement` for one span.
//! - `MUST` verify `Expected` matches the bytes at each span before replacing
//!   them (mechanism: `Source[Start..End] == Expected`).
//! - `MUST NOT` re-read an edit's own replacement as source (mechanism: output
//!   built from the original source between spans).
//! - Refuses a span outside the source or reversed as `Range`, a span that
//!   splits a UTF-8 code point as `Boundary`, overlapping spans as `Overlap`,
//!   two insertions at one point or an insertion touching a replacement as
//!   `AmbiguousInsertion`, bytes that differ from `Expected` as `Drift`, and a
//!   realised length that overflows as `Capacity` (mechanism:
//!   `Result`/`match`).
//!
//! ## Limits
//!
//! - Does not write to disk; the call is all-or-nothing and returns text only.
//! - Does not convert spans between OXC byte offsets and UTF-16 code units; the
//!   caller supplies byte spans.
//!
//! Because: most mutations change one declaration in a large emitted file;
//! `Expected` proves the edit landed on the bytes it was computed from.
//!
//! Implementation detail: the edits are sorted once, and the result is built
//! from the source between them, so an edit's own replacement is never
//! re-read as source. The call is all-or-nothing and writes nothing.

/// One validated range edit.
pub mod Edit;

/// Why a set of edits could not be applied.
pub mod Refusal;

/// Apply the edits to one source text, or refuse all of them.
pub mod Fn;
