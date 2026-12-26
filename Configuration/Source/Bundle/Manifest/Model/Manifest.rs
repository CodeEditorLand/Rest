//! # Bundle::Manifest::Model::Manifest: the workbench bundle manifest
//!
//! ## Contract
//!
//! - `Struct`: the `land.rest.bundle.v1` document - build identity, the variant
//!   and entry, the declared files with their byte length and SHA-256, the
//!   runtime roots, and the input digests.
//!
//! ## Limits
//!
//! - The manifest is a directory contract: it does not embed the bundle's
//!   contents.

/// The Rest–Sky workbench bundle manifest.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Struct {

	/// The manifest schema identifier.
	pub Schema:String,

	/// The stable identifier for this bundle build.
	#[serde(rename = "buildId")]
	pub BuildID:String,

	/// The producer identity.
	pub Producer:Producer::Struct,

	/// The build profile.
	pub Profile:String,

	/// The resolved route.
	pub Route:String,

	/// The workbench variant.
	pub Variant:String,

	/// The bundle mode.
	pub Mode:String,

	/// The public base URL of the bundle directory.
	pub Base:String,

	/// The entry file, relative to `Base`.
	pub Entry:String,

	/// The Rest shim set the plan selected.
	pub Shims:Vec<String>,

	/// The Sky overlay profile the plan selected.
	pub Overlays:Vec<String>,

	/// Every bundle file, sorted by path.
	pub Files:Vec<File::Struct>,

	/// The runtime roots.
	pub Runtime:Runtime::Struct,

	/// The input identities.
	pub Inputs:Inputs::Struct,
}

use serde::{Deserialize, Serialize};

use super::{File, Inputs, Producer, Runtime};
