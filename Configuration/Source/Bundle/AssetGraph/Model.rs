//! # Bundle::AssetGraph::Model: the static asset-graph document
//!
//! ## Contract
//!
//! - `Node`: one file in the graph - slash-normalised relative `Path`, `Kind`,
//!   bare `MIME`, `Route`, byte length and optional lowercase SHA-256 hex.
//! - `Graph`: the `land.rest.asset-graph.v1` document - schema, canonical
//!   metadata `Digest`, sorted `Nodes`, `Count` and `TotalBytes`.
//!
//! ## Limits
//!
//! - Metadata only: the graph never carries asset bytes.

/// The graph schema identifier.
pub const SCHEMA:&str = "land.rest.asset-graph.v1";

/// One file in the static asset graph.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Node {

	/// The root-relative path, with `/` separators.
	pub Path:String,

	/// The generic asset kind (`document`, `script`, `style`, `sourcemap`,
	/// `font`, `image`, `wasm`, `json`, `worker`, `nls`, `product` or
	/// `asset`).
	pub Kind:String,

	/// The bare media type for the path (`application/octet-stream` when the
	/// extension is unknown).
	#[serde(rename = "mime")]
	pub MIME:String,

	/// The route the embedded handler serves the path through (`no-content`,
	/// `css-shim`, `document`, `script`, `style`, `font`, `image`, `wasm`,
	/// `json`, `worker`, `nls`, `product` or `asset`).
	pub Route:String,

	/// The file's byte length.
	pub Bytes:u64,

	/// The lowercase SHA-256 hex digest of the file's bytes when content
	/// hashing was requested for this path.
	#[serde(
		default,
		rename = "sha256",
		skip_serializing_if = "Option::is_none"
	)]
	pub SHA256:Option<String>,
}

/// The static asset graph of one directory tree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Graph {
	/// The graph schema identifier (`land.rest.asset-graph.v1`).
	pub Schema:String,

	/// Lowercase SHA-256 over the canonical metadata lines of `Nodes`.
	pub Digest:String,

	/// Every file in the graph, sorted by `Path`.
	pub Nodes:Vec<Node>,

	/// The number of files in the graph.
	pub Count:usize,

	/// The sum of `Bytes` over every node.
	pub TotalBytes:u64,
}

use serde::{Deserialize, Serialize};
