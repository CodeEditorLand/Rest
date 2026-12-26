//! # Bundle::Builder::Emit: the build modes
//!
//! ## Contract
//!
//! - Declares `Build` (mode dispatch), `Single` (one file per entry), `Whole`
//!   (one concatenated file and combined map), `Fallback` (Rolldown), `Shake`
//!   (comment/empty line drop) and `Name` (the output file name).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one build step.

pub mod Build;

pub mod Fallback;

pub mod Name;

pub mod Shake;

pub mod Single;

pub mod Whole;
