//! # Bundle::AssetGraph: static graph of a bundle or embedded asset tree
//!
//! ## Contract
//!
//! - `Model::Node`: one file in the graph - slash-normalised relative `Path`,
//!   `Kind`, bare `Mime`, `Route`, byte length and optional lowercase SHA-256.
//! - `Model::Graph`: the `land.rest.asset-graph.v1` document - schema,
//!   canonical metadata `Digest`, sorted `Nodes`, `Count` and `TotalBytes`.
//! - `Classify::Fn(<Relative>) -> (Kind, MIME, Route)`: pure classification of
//!   one root-relative path into the generic asset kind, the bare media type
//!   (`Hosted::MIME`, `application/octet-stream` fallback) and the route the
//!   embedded handler serves it through (`no-content` for `.map`, `css-shim`
//!   for workbench CSS, otherwise the kind).
//! - `Collect::Fn(<Root>, <Hash>) -> Result<Graph>`: walks `Root` in sorted
//!   order and builds the graph; `Hash` decides per relative path whether the
//!   content SHA-256 is computed. `Collect::From_Files` builds the graph from
//!   already-hashed manifest rows without re-reading bytes.
//! - `Validate::Fn(&Graph, Required) -> Result<()>`: refuses a wrong schema, an
//!   invalid or duplicate path (exact or ASCII case-folded), a malformed
//!   digest, a mismatched `Digest`/`Count`/`TotalBytes`, or a missing required
//!   path. `Validate::Unreferenced` names graph nodes the expected set does not
//!   contain.
//! - `Write::Fn(<Path>, &Graph) -> Result<()>`: writes pretty JSON with a
//!   trailing newline, only when the bytes differ from the existing file.
//! - `Read::Fn(<Path>) -> Result<Graph>`: parses and validates one graph.
//!
//! ## Limits
//!
//! - Metadata only unless `SHA256` is present; the graph never embeds bytes.
//! - Hashing every node is O(total bytes); callers of large trees pass a
//!   selective predicate so unchanged build trees are not re-read.
//! - Duplicate detection folds ASCII case because the embedded asset map and
//!   Windows/macOS filesystems treat case-only path differences as one key.

pub mod Classify;

pub mod Collect;

pub mod Digest;

pub mod Model;

pub mod Read;

pub mod Validate;

pub mod Write;

#[cfg(test)]
mod Tests;
