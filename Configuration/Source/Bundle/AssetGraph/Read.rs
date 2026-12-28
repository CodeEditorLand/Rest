//! # Bundle::AssetGraph::Read: read and validate one asset graph
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Result<Graph>`: reads, parses and validates one graph
//!   document through `Validate::Fn`; refuses an unreadable, malformed or
//!   invalid document as `Err` (mechanism: `anyhow`).
//!
//! ## Limits
//!
//! - It validates the document only; it does not check that the files it names
//!   exist.

/// Read and validate one asset graph document.
pub fn Fn(At:&Path) -> Result<Graph> {

	let Text = std::fs::read_to_string(At)
		.map_err(|Each| anyhow!("asset graph read {}: {Each}", At.display()))?;

	let Parsed:Graph = serde_json::from_str(&Text).map_err(|Each| {
		anyhow!("asset graph parse {}: {Each}", At.display())
	})?;

	super::Validate::Fn(&Parsed, &[])?;

	Ok(Parsed)
}

use std::path::Path;

use anyhow::{Result, anyhow};

use super::Model::Graph;
