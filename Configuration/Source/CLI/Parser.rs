//! # CLI::Parser: the parser tree of the command surface
//!
//! ## Contract
//!
//! - `Root`: the clap parser.
//! - `Verb`: the verb enum and its defaults.
//! - `Version`: the version identity.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Root;

pub mod Verb;

pub mod Version;
