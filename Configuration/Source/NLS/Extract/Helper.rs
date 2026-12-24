//! # NLS::Extract::Helper: the per-file parse and module-id helpers
//!
//! ## Contract
//!
//! - `Messages_With(<Source>, <Kind>) -> Vec<String>`: every default message
//!   one module declares, parsed with `Kind`.
//! - `Module_Of(<Source>, <Kind>) -> Module_Keys`: the keys and messages one
//!   module declares, parsed with `Kind`.
//! - `Module_ID(<Root>, <Path>) -> String`: the module id of one file.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Messages_With;

pub mod Module_ID;

pub mod Module_Of;
