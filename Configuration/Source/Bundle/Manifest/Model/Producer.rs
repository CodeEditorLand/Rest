//! # Bundle::Manifest::Model::Producer: the producer identity
//!
//! ## Contract
//!
//! - `Struct`: the producer identity recorded in the manifest.
//!
//! ## Limits
//!
//! - It records only name and package version.

/// The producer identity recorded in the manifest.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Struct {

	/// The producer's name.
	pub Name:String,

	/// The producer's package version.
	pub Version:String,
}

use serde::{Deserialize, Serialize};
