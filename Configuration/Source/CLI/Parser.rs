//! # CLI::Parser: the parser tree of the command surface
//!
//! ## Contract
//!
//! - `Root`: the clap parser.
//! - `Verb`: the verb enum and its defaults.
//! - `Registry`: the typed verb/flag registry (flags, defaults, closed value
//!   sets, completion candidates and the script contract).
//! - `Version`: the version identity.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Root;

pub mod Registry;

pub mod Verb;

pub mod Version;
