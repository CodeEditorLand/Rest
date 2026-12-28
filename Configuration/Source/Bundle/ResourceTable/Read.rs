//! # Bundle::ResourceTable::Read: read and validate one resource table
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Result<Table>`: reads the JSON document at `At`, parses it
//!   as a `Table` and runs `Validate::Fn` before returning it.
//! - Refuses a read, parse or validation failure as `Err` (mechanism:
//!   `anyhow`).
//!
//! ## Limits
//!
//! - It trusts the document's row metadata; it does not read the source or
//!   destination files.

/// Read and validate one resource table document.
pub fn Fn(At:&Path) -> Result<Table> {

	let Text = std::fs::read_to_string(At).map_err(|Each| {
		anyhow!("resource table read {}: {Each}", At.display())
	})?;

	let Table:Table = serde_json::from_str(&Text).map_err(|Each| {
		anyhow!("resource table parse {}: {Each}", At.display())
	})?;

	super::Validate::Fn(&Table)?;

	Ok(Table)
}

use std::path::Path;

use anyhow::{Result, anyhow};

use super::Model::Table;
