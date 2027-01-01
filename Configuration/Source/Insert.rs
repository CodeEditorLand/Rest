//! # Insert: one statement after a named anchor
//!
//! ## Contract
//!
//! - `Fn::Fn(<Text>, <Anchor>, <Payload>, <Marker>) ->
//!   Outcome::InsertOutcomeEnum`: finds the single occurrence of the literal
//!   `<Anchor>` and inserts `<Payload>` on its own line after it, under a
//!   marker stamped with the payload fingerprint.
//! - `Outcome::InsertOutcomeEnum::Inserted(<Text>)`: the rewritten module;
//!   `AlreadyPresent` when the stamped marker is present; `Stale(<Head>)` when
//!   the marker head is present with a different payload fingerprint;
//!   `Absent(<Anchor>)` when the anchor is missing; `Ambiguous(<Count>)` when
//!   it occurs more than once.
//! - `MUST` put the fingerprint inside the marker comment, not after `*/`
//!   (mechanism: `Marker::strip_suffix("*/")`).
//! - Refuses a missing anchor as a silent skip: returns `Absent` with the
//!   anchor text (mechanism: `Outcome`).
//! - Refuses an ambiguous anchor: returns `Ambiguous` with the occurrence count
//!   (mechanism: `Text::matches(...).count()` + `match`).
//! - Refuses a stale marker for a different payload: returns `Stale`
//!   (mechanism: marker-head `contains` + `match`).
//!
//! ## Limits
//!
//! - Matches literal text, not a structure; an anchor that has to recognise a
//!   structure belongs in `Patch`, computed from an AST node.
//! - Does not re-indent the payload; the anchor must be a whole statement or
//!   line prefix the caller has verified.
//! - The fingerprint is a 64-bit FNV-1a hash, not cryptographic.
//!
//! Implementation detail: the payload is inserted on its own line after the
//! anchor, which must therefore be a whole statement or line prefix the caller
//! has verified. Nothing is re-indented.
//!
//! Because: regex-based insertion silently skipped on a rename or reformat;
//! naming the anchor exactly turns that silence into a fact the build can
//! refuse.

/// What one insertion did.
pub mod Outcome;

/// Insert a payload after the first occurrence of an anchor.
pub mod Fn;

/// A stable fingerprint of one payload, so a marker can name what it marks.
pub mod Fingerprint;
