//! # CLI::Run::Build::Watch::Model: the Watch pipeline state machine and its atlas
//!
//! ## Contract
//!
//! - `AtlasNodes`: the Watch machine's Atlas nodes.
//! - `Machine`: the declared Watch pipeline state machine.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod AtlasNodes;

pub mod Machine;
