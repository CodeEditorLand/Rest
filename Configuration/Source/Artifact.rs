//! # Artifact: placing a provider module where the contract expects it
//!
//! ## Contract
//!
//! - `DataPrefix: &str`: the `data:text/javascript,` prefix that marks a
//!   candidate as an inline JavaScript body.
//! - `Candidate`: one source for one destination (`From`, `To`, `Recursive`,
//!   `Force`, `Exclude`).
//! - `Outcome`: what one candidate set realised (`Published`, `Unchanged`,
//!   `Missing`, `Conflict`, `Refused`).
//! - `Fn(&[Candidate]) -> Outcome`: realises the first candidate whose source
//!   exists - inline bodies through `Inline::Fn`, files and trees through
//!   `Realise::Fn`.
//! - `MUST` return `Missing` when no candidate source exists, and `MUST NOT`
//!   treat a differing destination that may not be overwritten as `Unchanged`
//!   (mechanism: `Outcome::Conflict`).
//! - Refuses an I/O error other than `NotFound` with `Outcome::Refused` and the
//!   cause (mechanism: `std::io::ErrorKind` match).
//!
//! ## Limits
//!
//! - `Force` is carried from the contract; when false, a differing destination
//!   is left untouched and reported as `Conflict`.
//! - Freshness by size and time is a fast path, not proof of content identity.
//!
//! Schema index: `Artifact` declares the candidate model and `Fn`, and five
//! children: `Inline`, `Copy`, `Realise`, `Place`, `Server`.

pub mod Copy;

pub mod Inline;

pub mod Model;

pub mod Operation;

pub mod Place;

pub mod Realise;

pub mod Server;
