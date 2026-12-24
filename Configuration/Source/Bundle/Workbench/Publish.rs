//! # Bundle::Workbench::Publish: atomic publication of the staging tree
//!
//! ## Contract
//!
//! - Declares `Publish` (publish the staging directory as `Out`) and
//!   `Remove_Path` (remove one file or directory).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one operation.

pub mod Publish;

pub mod Remove_Path;
