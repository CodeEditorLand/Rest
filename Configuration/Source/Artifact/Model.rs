//! # Artifact::Model: the candidate model
//!
//! ## Contract
//!
//! - Declares `DataPrefix` (the inline JavaScript prefix), `Candidate` (one
//!   source for one destination) and `Outcome` (what one candidate set
//!   realised).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one shape.

pub mod Candidate;

pub mod DataPrefix;

pub mod Outcome;
