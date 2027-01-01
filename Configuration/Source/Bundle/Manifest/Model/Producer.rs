//! # Bundle::Manifest::Model::Producer: the producer identity
//!
//! ## Contract
//!
//! - `ModelProducer`: the producer identity recorded in the manifest.
//!
//! ## Limits
//!
//! - It records only the producer name and its semantic producer version; the
//!   Rest package version is not recorded so cached bundle output stays stable
//!   across unrelated package-version bumps.

/// The producer identity recorded in the manifest.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelProducer {

	/// The producer's name.
	pub Name: String,

	/// The producer's semantic version (`PRODUCER_VERSION`).
	pub Version: String,
}

use serde::{Deserialize, Serialize};
