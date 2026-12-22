//! # Bundle: multi-file output
//!
//! ## Contract
//!
//! - `Fn(Configuration::Bundle::Struct) -> anyhow::Result<Outcome::Struct>`:
//!   builds the configured bundle through
//!   `Builder::Struct::Fn(Config).Build()`.
//! - `MUST NOT` default to a Node build: the default mode is single-file
//!   compilation, and Rolldown is `Mode::Enum::Rolldown`, selected by name.
//! - Refuses a build error from the builder (mechanism: `anyhow::Result`).
//!
//! ## Limits
//!
//! - It is the only entry point; mode dispatch and every write happen in
//!   `Builder` under its one `OutputDir`.

pub mod Builder;

pub mod Entry;

pub mod Manifest;

pub mod Mode;

pub mod Outcome;

pub mod Rolldown;

pub mod Workbench;

use crate::Configuration;

/// Build the configured bundle.
pub fn Fn(
	Config:Configuration::Bundle::Struct,
) -> anyhow::Result<Outcome::Struct> {
	Builder::Struct::Fn(Config).Build()
}
