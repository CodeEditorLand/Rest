//! # Bundle::Workbench::Entry: preparing and reading the workbench entry
//!
//! ## Contract
//!
//! - Declares `Prepare_Entry` (the entry Rolldown reads), `Rewrite_Import`
//!   (the literal relative import), `Collect_Files` (every staged file) and
//!   `Kind_Of` (the manifest kind of one file).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one operation.

pub mod Collect_Files;

pub mod Kind_Of;

pub mod Prepare_Entry;

pub mod Rewrite_Import;
