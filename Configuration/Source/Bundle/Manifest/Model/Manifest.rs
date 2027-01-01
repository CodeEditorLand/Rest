//! # Bundle::Manifest::Model::Manifest: the workbench bundle manifest
//!
//! ## Contract
//!
//! - `ModelManifest`: the `land.rest.bundle.v1` document - build identity, the variant
//!   and entry, the declared files with their byte length and SHA-256, the
//!   runtime roots, the input digests and the additive `assets` rows for
//!   runtime assets copied from the compiled tree.
//!
//! ## Limits
//!
//! - The manifest is a directory contract: it does not embed the bundle's
//!   contents. `assets` is additive: every asset is also a declared file, old
//!   manifests without `assets` read as an empty list, and the existing
//!   `runtime` roots are unchanged.

/// The Rest–Sky workbench bundle manifest.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelManifest {

	/// The manifest schema identifier.
	pub Schema: String,

	/// The stable identifier for this bundle build.
	#[serde(rename = "buildID")]
	pub BuildID: String,

	/// The producer identity.
	pub Producer: Producer::ModelProducer,

	/// The build profile.
	pub Profile: String,

	/// The resolved route.
	pub Route: String,

	/// The workbench variant.
	pub Variant: String,

	/// The bundle mode.
	pub Mode: String,

	/// The public base URL of the bundle directory.
	pub Base: String,

	/// The entry file, relative to `Base`.
	pub Entry: String,

	/// The Rest shim set the plan selected.
	pub Shims: Vec<String>,

	/// The Sky overlay profile the plan selected.
	pub Overlays: Vec<String>,

	/// Every bundle file, sorted by path.
	pub Files: Vec<File::ModelFile>,

	/// The runtime roots.
	pub Runtime: Runtime::ModelRuntime,

	/// The input identities.
	pub Inputs: Inputs::ModelInputs,

	/// Runtime assets copied from the compiled tree into the bundle. Additive
	/// to `files`: every asset is also a declared file. Absent in manifests
	/// written before this field existed and then read as an empty list.
	#[serde(default)]
	pub Assets: Vec<Asset::ModelAsset>,
}

use serde::{Deserialize, Serialize};

use Common::Bundle::Manifest::Model::File;

use super::{Asset, Inputs, Producer, Runtime};
