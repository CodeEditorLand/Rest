//! # Bundle::AssetGraph::Digest: canonical metadata digest of the graph nodes
//!
//! ## Contract
//!
//! - `Fn(&[Node]) -> String`: lowercase SHA-256 over the canonical metadata
//!   line of every node in order - `Path`, `Kind`, `MIME`, `Route`, `Bytes` and
//!   `SHA256` (or `-` when absent), NUL-separated and newline-terminated.
//!
//! ## Limits
//!
//! - Metadata only: the digest changes when a path, classification, size or
//!   recorded content digest changes; it does not read the files.
//! - Callers pass nodes already sorted by `Path` so the digest is stable.

/// Lowercase SHA-256 of the canonical metadata lines of `Nodes`.
pub(crate) fn Fn(Nodes:&[Node]) -> String {

	let mut Material = String::new();

	for Node in Nodes {
		Material.push_str(&Node.Path);

		Material.push('\0');

		Material.push_str(&Node.Kind);

		Material.push('\0');

		Material.push_str(&Node.MIME);

		Material.push('\0');

		Material.push_str(&Node.Route);

		Material.push('\0');

		Material.push_str(&Node.Bytes.to_string());

		Material.push('\0');

		Material.push_str(Node.SHA256.as_deref().unwrap_or("-"));

		Material.push('\n');
	}

	Hosted::Digest::Bytes::Fn(Material.as_bytes())
}

use super::Model::Node;
