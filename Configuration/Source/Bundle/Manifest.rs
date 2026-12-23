//! # Bundle::Manifest: the request and manifest of the Rest–Sky bundle protocol
//!
//! ## Contract
//!
//! - `Request`: the `land.rest.bundle.request.v1` document - build id, profile,
//!   route, variant, mode, logical entry, base URL, shims, overlays and the
//!   optional bundler inputs.
//! - `Manifest`: the `land.rest.bundle.v1` document - build identity, the
//!   variant and entry, the declared files with their byte length and SHA-256,
//!   the runtime roots, and the input digests.
//! - `Hash_Bytes` and `Hash_File`: lowercase SHA-256 hex of bytes or a file.
//! - `Read`, `Write` and `Verify`: parse a manifest, serialise one, and check
//!   every declared file against its bytes and hash.
//! - Refuses an unknown schema or a missing or mismatched file as `Err`.
//!
//! ## Limits
//!
//! - The manifest is a directory contract: it does not embed the bundle's
//!   contents, and `Verify` checks only the files listed in it.
//! - It does not validate request policy; `Bundle::Workbench` owns the variant,
//!   mode, entry and base checks.

use std::{collections::BTreeMap, path::Path};

use anyhow::{Result, anyhow, bail};
use serde::{Deserialize, Serialize};

/// The request schema this module reads.
pub const Request_Schema:&str = "land.rest.bundle.request.v1";

/// The manifest schema this module writes.
pub const Manifest_Schema:&str = "land.rest.bundle.v1";

/// One workbench bundle request.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Request {
	/// The request schema identifier.
	#[serde(default)]
	pub Schema:String,

	/// The stable identifier for this bundle build.
	#[serde(default)]
	pub BuildId:String,

	/// The build profile that selected this request.
	#[serde(default)]
	pub Profile:String,

	/// The resolved build route.
	#[serde(default)]
	pub Route:String,

	/// The workbench variant (`electron`, `browser`, `workbench`, `sessions`).
	#[serde(default)]
	pub Variant:String,

	/// The bundle mode; only `bundled` is produced here.
	#[serde(default)]
	pub Mode:String,

	/// The logical workbench entry (`workbench`).
	#[serde(default)]
	pub Entry:String,

	/// The public base URL of the bundle directory.
	#[serde(default)]
	pub BaseUrl:String,

	/// The Rest shim set the plan selected.
	#[serde(default)]
	pub Shims:Vec<String>,

	/// The Sky overlay profile the plan selected.
	#[serde(default)]
	pub Overlays:Vec<String>,

	/// Whether Rolldown minifies the bundle.
	#[serde(default)]
	pub Minify:Option<bool>,

	/// Compile-time defines passed to Rolldown.
	#[serde(default)]
	pub Defines:BTreeMap<String, serde_json::Value>,

	/// Externals; a bundled workbench must not declare any.
	#[serde(default)]
	pub Externals:Vec<String>,

	/// The compiled-source digest, when the caller already computed it.
	#[serde(default)]
	pub SourceDigest:String,

	/// The cache key, when the caller already computed it.
	#[serde(default)]
	pub CacheKey:String,

	/// The default bundle directory, when `--Out` is not supplied.
	#[serde(default)]
	pub OutDir:String,
}

/// The producer identity recorded in the manifest.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Producer {
	/// The producer's name.
	pub Name:String,

	/// The producer's package version.
	pub Version:String,
}

/// One file declared by the manifest.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct File {
	/// The bundle-relative path, with `/` separators.
	pub Path:String,

	/// The file kind (`entry`, `chunk`, `css`, `worker`, `wasm`, `nls`,
	/// `product`, `asset` or `sourcemap`).
	pub Kind:String,

	/// The file's byte length.
	pub Bytes:u64,

	/// The lowercase SHA-256 hex digest of the file's bytes.
	#[serde(rename = "sha256")]
	pub Sha256:String,
}

/// The runtime roots the manifest exposes.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Runtime {
	/// The runtime root the workbench's `FileAccess` resolves computed imports
	/// against; in bundled mode it is under the manifest `base`.
	#[serde(rename = "vscodeFileRoot")]
	pub VscodeFileRoot:String,

	/// The Worker UI base URL.
	pub WorkerBase:String,

	/// The NLS script URL.
	pub Nls:String,

	/// The product configuration URL.
	pub Product:String,
}

/// The input identities recorded by the manifest.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Inputs {
	/// The compiled-source digest.
	pub SourceDigest:String,

	/// The cache key of this request and its inputs.
	pub CacheKey:String,

	/// The logical entry (`workbench`).
	pub Entry:String,
}

/// The Rest–Sky workbench bundle manifest.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
	/// The manifest schema identifier.
	pub Schema:String,

	/// The stable identifier for this bundle build.
	pub BuildId:String,

	/// The producer identity.
	pub Producer:Producer,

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
	pub Files:Vec<File>,

	/// The runtime roots.
	pub Runtime:Runtime,

	/// The input identities.
	pub Inputs:Inputs,
}

/// The lowercase SHA-256 hex digest of `Bytes`.
pub fn Hash_Bytes(Bytes:&[u8]) -> String {
	use sha2::Digest as _;

	let Digest = sha2::Sha256::digest(Bytes);

	hex::encode(&Digest)
}

/// The byte length and lowercase SHA-256 hex digest of one file.
pub fn Hash_File(Path:&Path) -> Result<(u64, String)> {
	let Bytes = std::fs::read(Path)
		.map_err(|Each| anyhow!("read {}: {Each}", Path.display()))?;

	Ok((Bytes.len() as u64, Hash_Bytes(&Bytes)))
}

impl Manifest {
	/// Read and validate one manifest's schema.
	pub fn Read(At:&Path) -> Result<Self> {
		let Text = std::fs::read_to_string(At).map_err(|Each| {
			anyhow!("manifest read {}: {Each}", At.display())
		})?;

		let Parsed:Self = serde_json::from_str(&Text).map_err(|Each| {
			anyhow!("manifest parse {}: {Each}", At.display())
		})?;

		if Parsed.Schema != Manifest_Schema {
			bail!(
				"manifest schema `{}` is not `{Manifest_Schema}`",
				Parsed.Schema
			);
		}

		Ok(Parsed)
	}

	/// Write one manifest as pretty JSON with a trailing newline.
	pub fn Write(At:&Path, Manifest:&Self) -> Result<()> {
		let Text = serde_json::to_string_pretty(Manifest)
			.map_err(|Each| anyhow!("manifest serialise: {Each}"))?;

		std::fs::write(At, format!("{Text}\n"))
			.map_err(|Each| anyhow!("manifest write {}: {Each}", At.display()))
	}

	/// Verify every declared file exists and matches its length and hash.
	pub fn Verify(&self, Dir:&Path) -> Result<()> {
		if self.Schema != Manifest_Schema {
			bail!(
				"manifest schema `{}` is not `{Manifest_Schema}`",
				self.Schema
			);
		}

		let Entry = Dir.join(&self.Entry);

		if !Entry.is_file() {
			bail!("manifest entry `{}` is missing", Entry.display());
		}

		for Each in &self.Files {
			if Each.Path.is_empty()
				|| Path::new(&Each.Path).is_absolute()
				|| Each.Path.split('/').any(|Part| Part == "..")
			{
				bail!(
					"manifest file path `{}` is not bundle-relative",
					Each.Path
				);
			}

			let At = Dir.join(&Each.Path);

			let Bytes = std::fs::read(&At).map_err(|Cause| {
				anyhow!("manifest file {}: {Cause}", At.display())
			})?;

			if Bytes.len() as u64 != Each.Bytes {
				bail!(
					"manifest file {} is {} bytes, expected {}",
					Each.Path,
					Bytes.len(),
					Each.Bytes
				);
			}

			let Digest = Hash_Bytes(&Bytes);

			if Digest != Each.Sha256 {
				bail!(
					"manifest file {} digest {} != {}",
					Each.Path,
					Digest,
					Each.Sha256
				);
			}
		}

		Ok(())
	}
}
