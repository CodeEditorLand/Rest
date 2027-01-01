//! # CLI::Run::Build::Watch::Mount: the URL -> working-tree map the dev server serves
//!
//! ## Contract
//!
//! - `Struct { URL, Path }`: one mounted destination - `URL` is a
//!   `Store::Interface::Host::Declaration::Entry` `To` (bundle-relative, e.g.
//!   `Static/Application/vs`), `Path` is the absolute source path
//!   (`Land/<From>`).
//! - `Table(Land) -> Vec<Struct>`: reads
//!   `Store::Interface::Host::Declaration::Entry::Defaults()` for the `Tauri`
//!   host (`Mode == "Disk"`), mapping `To` to `Land/<From>`; rows whose source
//!   does not exist yet are kept (a request answers 404 until the producer
//!   writes it).
//! - `Resolve(Table, Request_Path) -> Option<PathBuf>`: strips the query and
//!   fragment, rejects `..` segments (on `/` and the host separator) and rooted
//!   or prefixed relative paths, normalizes the workbench spellings
//!   (`Static/Application/out/`, `Static/node_modules/`,
//!   `Static/node_modules.asar/`, `Static/extensions.manifest.json`), maps `/`
//!   and `/index.html` to the `index.html` row, and matches the longest mounted
//!   `URL` prefix (`/<URL>` exact, or `/<URL>/<rest>` under a directory);
//!   `None` when nothing owns the path or the request names a directory.
//! - Refuses a traversal path and an empty path as `None`.
//!
//! ## Limits
//!
//! - No directory index other than the explicit `/` -> `index.html` row.
//! - Does not verify that a resolved path stays inside the mounted directory
//!   beyond rejecting traversal and rooted or prefixed paths.

pub mod Normalize;

pub mod Resolve;

pub mod Table;

/// One mounted destination.
pub struct WatchMount {
	/// The bundle-relative URL prefix (`Static/Application/vs`).
	pub URL: String,

	/// The absolute source path on disk.
	pub Path: PathBuf,
}

use std::path::PathBuf;
