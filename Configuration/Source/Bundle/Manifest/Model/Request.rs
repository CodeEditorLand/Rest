//! # Bundle::Manifest::Model::Request: one workbench bundle request
//!
//! ## Contract
//!
//! - `ModelRequestRow`: the `land.rest.bundle.request.v1` document - build id, profile,
//!   route, variant, mode, logical entry, base URL, shims, overlays and the
//!   optional bundler inputs.
//!
//! ## Limits
//!
//! - It does not validate request policy; `Bundle::Workbench` owns the variant,
//!   mode, entry and base checks.

/// One workbench bundle request.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelRequestRow {

	/// The request schema identifier.
	#[serde(default)]
	pub Schema: String,

	/// The stable identifier for this bundle build.
	#[serde(default)]
	#[serde(rename = "buildID")]
	pub BuildID: String,

	/// The build profile that selected this request.
	#[serde(default)]
	pub Profile: String,

	/// The resolved build route.
	#[serde(default)]
	pub Route: String,

	/// The workbench variant (`electron`, `browser`, `workbench`, `sessions`).
	#[serde(default)]
	pub Variant: String,

	/// The bundle mode; only `bundled` is produced here.
	#[serde(default)]
	pub Mode: String,

	/// The logical workbench entry (`workbench`).
	#[serde(default)]
	pub Entry: String,

	/// The public base URL of the bundle directory.
	#[serde(default)]
	#[serde(rename = "baseURL")]
	pub BaseURL: String,

	/// The Rest shim set the plan selected.
	#[serde(default)]
	pub Shims: Vec<String>,

	/// The Sky overlay profile the plan selected.
	#[serde(default)]
	pub Overlays: Vec<String>,

	/// Whether Rolldown minifies the bundle.
	#[serde(default)]
	pub Minify: Option<bool>,

	/// Compile-time defines passed to Rolldown.
	#[serde(default)]
	pub Defines: BBTreeMap<String, serde_json::Value>,

	/// Externals; a bundled workbench must not declare any.
	#[serde(default)]
	pub Externals: Vec<String>,

	/// The compiled-source digest, when the caller already computed it.
	#[serde(default)]
	pub SourceDigest: String,

	/// The cache key, when the caller already computed it.
	#[serde(default)]
	pub CacheKey: String,

	/// The default bundle directory, when `--Out` is not supplied.
	#[serde(default)]
	pub OutDir: String,
}

use bbtree::unsync::BBTreeMap;

use serde::Deserialize;
