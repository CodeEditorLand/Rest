//! # CLI::Run::Build::Watch::Pipeline::Owner: path classification and owned modules
//!
//! ## Contract
//!
//! - `Classify`: maps a changed path to the action that owns it.
//! - `Owned_Modules`: the tree-relative modules the rewrite families own.
//! - `Drag_Modules`: the tree-relative modules the `Drag` program set owns.
//! - `Program`: resolves a bare command name through `PATH` and `PATHEXT`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Classify;

pub mod Drag_Modules;

pub mod Owned_Modules;

pub mod Program;
