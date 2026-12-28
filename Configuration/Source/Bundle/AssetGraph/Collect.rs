//! # Bundle::AssetGraph::Collect: build the graph from a directory or manifest rows
//!
//! ## Contract
//!
//! - `Fn(<Root>, <Hash>) -> Result<Graph>`: walks `Root` in sorted order, adds
//!   one node per regular file with its slash-normalised relative path, kind,
//!   bare MIME type, embedded route and byte length, computes the SHA-256 only
//!   when `Hash(relative)` is true, sorts by path and folds `Count`,
//!   `TotalBytes` and the canonical metadata `Digest`.
//! - `From_Files(<Files>) -> Graph`: builds the graph from already-hashed
//!   manifest rows (`Path`, `Kind`, `Bytes`, `SHA256`) without re-reading the
//!   bytes; MIME and route are classified from the path.
//! - Refuses a missing or non-directory root, a walk error, a metadata error or
//!   a digest error as `Err` (mechanism: `anyhow`).
//!
//! ## Limits
//!
//! - `Fn` follows `WalkDir` and includes only regular files (no symlinks,
//!   directories or special files).
//! - `From_Files` trusts the manifest rows' `Bytes`/`SHA256`; it does not
//!   verify them against disk.

/// Walk `Root` and build the static asset graph.
pub fn Fn(Root:&Path, Hash:fn(&str) -> bool) -> Result<Graph> {

	if !Root.is_dir() {
		bail!("asset graph root is not a directory: {}", Root.display());
	}

	let mut Nodes:Vec<Node> = Vec::new();

	for Each in walkdir::WalkDir::new(Root).sort_by_file_name() {
		let Item = Each.map_err(|Cause| {
			anyhow!("asset graph walk {}: {Cause}", Root.display())
		})?;

		if !Item.file_type().is_file() {
			continue;
		}

		let Path = Item.path();

		let Relative = Path.strip_prefix(Root).map_err(|Cause| {
			anyhow!("asset graph relative {}: {Cause}", Path.display())
		})?;

		let Relative = Hosted::Path::Slash::Fn(&Relative.to_string_lossy());

		let (Kind, MIME, Route) = super::Classify::Fn(&Relative);

		let SHA256 = if Hash(&Relative) {
			Some(
				Hosted::Digest::File::Fn(Path)
					.map_err(|Cause| anyhow!("asset graph digest {Cause}"))?,
			)
		} else {
			None
		};

		Nodes.push(Node {
			Path:Relative,

			Kind:Kind.to_string(),

			MIME:MIME.to_string(),

			Route:Route.to_string(),

			Bytes:Item
				.metadata()
				.map_err(|Cause| {
					anyhow!("asset graph metadata {}: {Cause}", Path.display())
				})?
				.len(),

			SHA256,
		});
	}

	Ok(Graph::Assemble(Nodes))
}

/// Build the graph from already-hashed manifest rows without re-reading bytes.
pub fn From_Files(Files:&[File]) -> Graph {

	let Nodes = Files
		.iter()
		.map(|Each| {
			let (_, MIME, Route) = super::Classify::Fn(&Each.Path);

			Node {
				Path:Each.Path.clone(),

				Kind:Each.Kind.clone(),

				MIME:MIME.to_string(),

				Route:Route.to_string(),

				Bytes:Each.Bytes,

				SHA256:Some(Each.SHA256.clone()),
			}
		})
		.collect();

	Graph::Assemble(Nodes)
}

impl Graph {

	/// Fold sorted nodes into a graph with its count, byte total and digest.
	fn Assemble(mut Nodes:Vec<Node>) -> Self {
		Nodes.sort_by(|Left, Right| Left.Path.cmp(&Right.Path));

		let Count = Nodes.len();

		let TotalBytes = Nodes.iter().map(|Node| Node.Bytes).sum();

		let Digest = super::Digest::Fn(&Nodes);

		Self {
			Schema:super::Model::SCHEMA.to_string(),

			Digest,

			Nodes,

			Count,

			TotalBytes,
		}
	}
}

use std::path::Path;

use anyhow::{Result, anyhow, bail};

use super::Model::{Graph, Node};

use crate::Bundle::Manifest::Model::File::Struct as File;
