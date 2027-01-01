//! # Bundle::Fn: build the configured bundle
//!
//! ## Contract
//!
//! - `Fn(Configuration::Stage::Bundle::Struct) ->
//!   anyhow::Result<Outcome::BundleOutcomeRow>`: builds the configured bundle through
//!   `Builder::BundleBuilder::Fn(Config).Build()`.
//! - `MUST NOT` default to a Node build: the default mode is single-file
//!   compilation, and Rolldown is `Mode::Enum::Rolldown`, selected by name.
//! - Refuses a build error from the builder (mechanism: `anyhow::Result`).
//!
//! ## Limits
//!
//! - It is the only entry point; mode dispatch and every write happen in
//!   `Builder` under its one `OutputDir`.

/// Build the configured bundle.
pub fn Fn(
	Config: Configuration::Stage::Bundle::StageBundleRow,
) -> anyhow::Result<Outcome::BundleOutcomeRow> {

	Builder::BundleBuilder::Fn(Config).Build()
}

use crate::Configuration;

use super::{Builder, Outcome};
