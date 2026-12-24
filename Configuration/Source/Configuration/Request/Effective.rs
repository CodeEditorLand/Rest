//! # Effective: the compiler profile, with where each value came from
//!
//! ## Contract
//!
//! - `Fn(EditorRoot) -> Option<Declared>`: reads `src/tsconfig.base.json` and,
//!   when readable, `src/tsconfig.json`, merges the second over the first, and
//!   returns the declared settings; `ExtendsResolved` is true only when the
//!   second file was read.
//! - `Resolve(Declared, Product, Fallback) -> Effective`: answers one setting
//!   with its origin - `Declared` when the product choice equals the declared
//!   value ignoring ASCII case, `Inherited` when only the declaration states
//!   it, `Override` otherwise.
//! - Refuses a missing or malformed base document: `None` (mechanism: `Option`
//!   from `Read`).
//! - `MUST NOT` guess a setting the document does not declare: `None`
//!   (mechanism: `Option` fields on `Declared`).
//!
//! ## Limits
//!
//! - Only the two files are read; an `extends` key is not parsed, and
//!   `ExtendsResolved` records only whether `src/tsconfig.json` was read.
//! - Only the string and boolean options listed on `Declared` are read.
//!
//! Because: without the origin, a default and a decision are
//! indistinguishable, and a later stage can silently reintroduce a value
//! nobody chose.

pub mod Flag;

pub mod Fn;

pub mod Merge;

pub mod Model;

pub mod Read;

pub mod Resolve;

pub mod Text;
