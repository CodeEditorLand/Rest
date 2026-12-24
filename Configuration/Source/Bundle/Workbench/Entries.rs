//! # Bundle::Workbench::Entries: the working boot entries
//!
//! ## Contract
//!
//! - Declares `Electron`, `Browser`, `Sessions` (the working boot entry for
//!   each variant) and `File` (the emitted entry file name).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one constant.

pub mod Browser;

pub mod Electron;

pub mod File;

pub mod Sessions;
