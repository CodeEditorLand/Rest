//! # CLI::Run::Build::Watch::Inject::Contract: the markers and compiled client
//!
//! ## Contract
//!
//! - `Marker_Begin` / `Marker_End`: the comment pair that delimits the injected
//!   block.
//! - `Live_Reload_Program`: the compiled `Inject/LiveReload.ts` program.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Live_Reload_Program;

pub mod Marker_Begin;

pub mod Marker_End;
