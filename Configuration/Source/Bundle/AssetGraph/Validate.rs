//! # Bundle::AssetGraph::Validate: structural and completeness validation
//!
//! ## Contract
//!
//! - `Fn(&Graph, Required) -> Result<()>`: refuses a wrong schema, a node path
//!   that is empty, absolute, backslash-separated or carries an empty, `.` or
//!   `..` segment, a duplicate path (exact or ASCII case-folded), a recorded
//!   SHA-256 that is not canonical lowercase hex, a `Count`/`TotalBytes`/
//!   `Digest` that does not match `Nodes`, or a required path absent from the
//!   graph (mechanism: `anyhow`).
//! - `Unreferenced(&Graph, &BTreeSet<String>) -> Vec<String>`: returns, in
//!   graph order, every node path the expected set does not contain - the stale
//!   or unreferenced assets of a materialized tree.
//!
//! ## Limits
//!
//! - It validates the document, not the files on disk; `Read::Fn` or the
//!   caller's own size check proves presence.
//! - `Required` matches ASCII case-insensitively; `Unreferenced` matches
//!   exactly.

/// Validate the graph's structure, digest, duplicates and required paths.
pub fn Fn(Graph:&Graph, Required:&[&str]) -> Result<()> {

	if Graph.Schema != super::Model::SCHEMA {
		bail!(
			"asset graph schema `{}` is not `{}`",

			Graph.Schema,

			super::Model::SCHEMA
		);
	}

	let mut Seen:BTreeMap<String, &str> = BTreeMap::new();

	let mut Total:u64 = 0;

	for Node in &Graph.Nodes {
		if Node.Path.is_empty()

			|| Node.Path.contains('\\')

			|| Node.Path.starts_with('/')

			|| Node
				.Path
				.split('/')
				.any(|Part| Part.is_empty() || Part == "." || Part == "..")

		{
			bail!("asset graph path `{}` is not root-relative", Node.Path);
		}

		let Folded = Node.Path.to_ascii_lowercase();

		if let Some(Previous) = Seen.insert(Folded, Node.Path.as_str()) {
			bail!(
				"asset graph duplicate path `{}` collides with `{Previous}`",

				Node.Path
			);
		}

		if let Some(Hash) = &Node.SHA256 {
			if !Hosted::Digest::Is_Canonical::Fn(Hash) {
				bail!(
					"asset graph sha256 for `{}` is not lowercase SHA-256 hex",

					Node.Path
				);
			}
		}

		Total = Total.saturating_add(Node.Bytes);
	}

	if Graph.Nodes.len() != Graph.Count {
		bail!(
			"asset graph count {} does not match {} node(s)",

			Graph.Count,

			Graph.Nodes.len()
		);
	}

	if Total != Graph.TotalBytes {
		bail!(
			"asset graph totalBytes {} does not match node sum {Total}",

			Graph.TotalBytes
		);
	}

	if Graph.Digest != super::Digest::Fn(&Graph.Nodes) {
		bail!("asset graph digest does not match its nodes");
	}

	for Path in Required {
		if !Seen.contains_key(&Path.to_ascii_lowercase()) {
			bail!("asset graph is missing required asset `{Path}`");
		}
	}

	Ok(())
}

/// Paths present in `Graph` that `Expected` does not contain.
pub fn Unreferenced(Graph:&Graph, Expected:&BTreeSet<String>) -> Vec<String> {

	Graph
		.Nodes
		.iter()
		.filter(|Node| !Expected.contains(&Node.Path))
		.map(|Node| Node.Path.clone())
		.collect()
}

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Result, bail};

use super::Model::Graph;
