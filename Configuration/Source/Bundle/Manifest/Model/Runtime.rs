//! # Bundle::Manifest::Model::Runtime: the runtime roots
//!
//! ## Contract
//!
//! - `ModelRuntime`: the runtime roots the manifest exposes - file root, worker base,
//!   NLS script and product configuration.
//!
//! ## Limits
//!
//! - In bundled mode the file root is under the manifest `base`.

/// The runtime roots the manifest exposes.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelRuntime {

	/// The runtime root the workbench's `FileAccess` resolves computed imports
	/// against; in bundled mode it is under the manifest `base`.
	#[serde(rename = "vscodeFileRoot")]
	pub VSCodeFileRoot: String,

	/// The Worker UI base URL.
	pub WorkerBase: String,

	/// The NLS script URL.
	#[serde(rename = "nls")]
	pub NLS: String,

	/// The product configuration URL.
	pub Product: String,
}

use serde::{Deserialize, Serialize};
