//! # Fact::Scan::Cache::Key: the content-addressed keys of one cached file
//!
//! ## Contract
//!
//! - `Contribution::Fn`: SHA-256 of the schema, kind, collector version,
//!   walk-relative path, content SHA-256, kinds digest and enum-table digest.
//! - `Symbols::Fn`: SHA-256 of the schema, kind, collector version,
//!   walk-relative path and content SHA-256.
//! - `Kinds::Fn`: SHA-256 of the serialized declared fact kinds; `None` when
//!   the kinds cannot be serialized (the caller runs without the cache).
//! - `Enums::Fn`: SHA-256 of the length-prefixed, key-sorted enum/const table.
//! - `Index::Fn`: SHA-256 of the schema, `index` kind, collector version and
//!   walk-relative path (empty content digest), the path-keyed lookup of one
//!   file's scan index entry before its content is read.
//! - `Index_Manifest::Fn`: SHA-256 of the schema, `index-manifest` kind and
//!   collector version (empty path and content digests), the indexed-path
//!   manifest key.
//!
//! ## Limits
//!
//! - Keys are strings; the caller turns one into a record path through
//!   `Store::Path`.
//! - The schema tag, kind tag and field separators are NUL bytes, which cannot
//!   occur in a relative path, a hex digest or a version string.

pub mod Contribution;

pub mod Enums;

pub mod Index;

pub mod Index_Manifest;

pub mod Kinds;

pub mod Symbols;
