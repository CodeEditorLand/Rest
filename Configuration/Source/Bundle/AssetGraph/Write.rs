//! # Bundle::AssetGraph::Write: write one asset graph
//!
//! ## Contract
//!
//! - `Fn(<Path>, &Graph) -> Result<()>`: writes the graph as pretty JSON with a
//!   trailing newline; when the file already holds those exact bytes the write
//!   is skipped so the file's mtime does not churn on an unchanged build.
//! - The write goes through `Hosted::File::WriteAtomic` (create missing
//!   parents, unique sibling temporary, rename over the target), so a reader
//!   never observes a half-written manifest and a failed write removes its
//!   temporary.
//! - Refuses a serialise or write failure as `Err` (mechanism: `anyhow`).
//!
//! ## Limits
//!
//! - It does not create the parent directory (the atomic writer does).

/// Write one asset graph as pretty JSON, only when its bytes changed.
pub fn Fn(At:&Path, Graph:&Graph) -> Result<()> {

	let Text = serde_json::to_string_pretty(Graph)
		.map_err(|Each| anyhow!("asset graph serialise: {Each}"))?;

	let Text = format!("{Text}\n");

	if std::fs::read_to_string(At).ok().as_deref() == Some(Text.as_str()) {
		return Ok(());
	}

	Hosted::File::WriteAtomic::Fn(At, &Text)
		.map_err(|Each| anyhow!("asset graph write: {Each}"))
}

use std::path::Path;

use anyhow::{Result, anyhow};

use super::Model::Graph;
