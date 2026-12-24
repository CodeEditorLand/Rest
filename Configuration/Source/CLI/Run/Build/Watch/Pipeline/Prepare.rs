//! # CLI::Run::Build::Watch::Pipeline::Prepare: the tree preparation actions
//!
//! ## Contract
//!
//! - `Apply_Tree_Rewrites`: runs the file-level rewrites, payload pass,
//!   accessor pass and substitute pass over the tree.
//! - `Seed_Polyfills`: bundles the shell polyfills into the live payload
//!   directory.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Apply_Tree_Rewrites;

pub mod Seed_Polyfills;
