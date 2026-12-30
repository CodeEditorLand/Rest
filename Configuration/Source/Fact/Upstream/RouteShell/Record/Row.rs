//! # Fact::Upstream::RouteShell::Row: one `Row(...)` call as a row
//!
//! ## Contract
//!
//! - `Fn(<Key>, &CallExpression, &BBTreeMap) -> Option<Row>`: builds one row
//!   from a `Row(Variant, Page, RouteID, Routes, Extra?)` call: the first three
//!   string arguments, the route-id array, the optional `Extra` object's `Boot`
//!   and `PackName`, and the embedder derived from the route's `Shape.Shell`
//!   (`desktop` for `Electron`/`Tauri`, else `browser`); `Origin` is left empty
//!   for the caller to fill.
//! - Refuses a call that is not the `Row` helper, or whose required arguments
//!   are missing or not strings, with `None` (mechanism: `Option`/`?`).
//!
//! ## Limits
//!
//! - Reads the `Extra` object's `Boot` and `PackName` keys only; any other
//!   extra key is ignored.
//! - Does not validate the route id against the catalog: an unknown id yields
//!   the `browser` embedder.
//!
//! Implementation detail: `Is_Row` is the callee check `Fn` uses; it is private
//! to this file.

pub mod Fn;

pub mod Is_Row;
