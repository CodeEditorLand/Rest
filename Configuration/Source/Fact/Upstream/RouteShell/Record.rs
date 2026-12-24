//! # Fact::Upstream::RouteShell::Record: one reflected row and its table
//!
//! ## Contract
//!
//! - `Embedder` derives the `Desktop` column from a shell name.
//! - `From` reflects a parsed program into rows.
//! - `Row` builds one `Row(...)` call as a row; `Rows` reflects a `ShellTable`
//!   object.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Embedder;

pub mod From;

pub mod Row;

pub mod Rows;
