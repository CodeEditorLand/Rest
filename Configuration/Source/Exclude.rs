//! # Exclude: the modules a product does not ship, as families of patterns
//!
//! ## Contract
//!
//! - `Kind`: how a family matches: `Path` (path glob), `Entry` (file name) or
//!   `Content` (text in the module).
//! - `Exclusion`: one family with its `Identity`, `Kind` and `Patterns`.
//! - `Path(<Module>) -> Vec<Exclusion>`: the families whose path or entry
//!   patterns match `<Module>`, with `\` normalised to `/`.
//! - `Content(<Text>) -> Vec<Exclusion>`: the content families whose patterns
//!   appear in `<Text>`.
//! - `MUST` keep exclusion as data: nothing is deleted by pattern (mechanism:
//!   both functions only return family rows).
//! - `BuiltIn::Entries` owns the typed shipping decision for every omitted
//!   upstream built-in; `Family::Fn` derives the `BuiltIn` family's patterns
//!   from `BuiltIn::Patterns` so the exclusion and its reason are one table.
//!
//! ## Limits
//!
//! - `Path` never answers a `Content` family, and `Content` never answers a
//!   `Path` or `Entry` family.
//! - A trailing `*` segment is a subtree prefix, not a single-segment glob (see
//!   `Pattern::Segments`).
//!
//! Because: the patterns are the decision; keeping them as data lets a product
//! select a closure instead of a filename test.

pub mod Content;

pub mod Exclusion;

pub mod Family;

pub mod Kind;

pub mod Path;

pub mod Pattern;

pub mod BuiltIn;
