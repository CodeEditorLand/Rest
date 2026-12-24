//! # CLI::Run::Build: the verbs that build artefacts
//!
//! ## Contract
//!
//! - `Artifact`: the `Artifact` verb.
//! - `Bundle`: bundle one entry with Rolldown.
//! - `Compile`: the `Compile` verb.
//! - `Watch`: the `Watch` verb.
//! - `WorkbenchBundle`: the `WorkbenchBundle` verb.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Artifact;

pub mod Bundle;

pub mod Compile;

pub mod Watch;

pub mod WorkbenchBundle;
