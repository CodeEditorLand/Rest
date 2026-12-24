//! # Fact::Member::Enums: the string-valued enum members the source declares
//!
//! ## Contract
//!
//! - `From(&Program) -> Vec<(String, String)>`: every `TSEnumDeclaration`
//!   member whose initializer is a string literal, as `(Enum.Member, value)`
//!   pairs in declaration order; numeric and computed members are skipped.
//! - `Scan(&[(&Path, &str)]) -> BBTreeMap<String, String>`: builds the
//!   cross-file enum table over candidate files' already-read text, parsing
//!   only text that mentions `enum ` and merging pairs with a later file
//!   winning on the same key.
//! - Refuses a member whose initializer is not a string literal, or whose name
//!   is neither an identifier nor a string literal, by skipping it (mechanism:
//!   `match`/`continue`).
//! - Refuses an unparseable file in `Scan` by contributing nothing (mechanism:
//!   diagnostics check); an unreadable file never reaches `Scan`, because the
//!   caller passes text only for files it read.
//!
//! ## Limits
//!
//! - `Scan` parses the supplied text itself and never touches the filesystem;
//!   the caller owns the single read.
//! - A file that mentions `enum ` is parsed here and again by `Collect::Fn`,
//!   because the cross-file table must be complete before any per-file
//!   collector runs and an OXC `Program` borrows its allocator, so the AST
//!   cannot cross that barrier without a larger refactor.
//! - Only string literal initializers are collected; no constant evaluation.
//!
//! Cohesive mechanism: `Collector`, `From` and `Scan` are one enum visitor -
//! `From` reads one program through the visitor and `Scan` builds the
//! cross-file table from it.
//!
//! Because: channel ids and other keys are often written as enum members, and
//! the per-file matcher cannot resolve a cross-file enum on its own.

pub mod Collector;

pub mod From;

pub mod Scan;
