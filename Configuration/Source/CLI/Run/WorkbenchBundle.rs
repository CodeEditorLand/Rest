//! # CLI::Run::WorkbenchBundle: the `WorkbenchBundle` verb
//!
//! ## Contract
//!
//! - `Struct`: the parsed arguments of one bundle request - the request JSON
//!   path and the output directory.
//! - `Fn(&Struct) -> anyhow::Result<()>`: reads the request from `--Request`
//!   (or `LAND_REST_BUNDLE_REQUEST`), resolves the output directory from
//!   `--Out` (or the request's `outDir`), runs `Bundle::Workbench::Fn`, and
//!   prints the manifest path and file count.
//! - Refuses a missing request path, an unreadable or unparsable request, and a
//!   missing output directory as `Err`.
//!
//! ## Limits
//!
//! - It does not compile the tree: the compiled tree must already exist under
//!   one of the paths `Bundle::Workbench` searches.

use std::path::Path;

/// The arguments of one `WorkbenchBundle` run.
pub struct Struct {
	/// Path to the request JSON, or `None` to read the environment variable.
	pub Request:Option<String>,

	/// Bundle output directory, or `None` to use the request's `outDir`.
	pub Out:Option<String>,
}

/// Run `WorkbenchBundle`.
///
/// # Errors
///
/// Returns an error when the request is missing, unreadable or invalid, when
/// no output directory is supplied, or when the bundle cannot be published.
pub fn Fn(Options:&Struct) -> anyhow::Result<()> {
	let Request_Path = Options
		.Request
		.clone()
		.or_else(|| std::env::var("LAND_REST_BUNDLE_REQUEST").ok())
		.filter(|Each| !Each.is_empty())
		.ok_or_else(|| {
			anyhow::anyhow!(
				"WorkbenchBundle: --Request or LAND_REST_BUNDLE_REQUEST is \
				 required"
			)
		})?;

	let Raw = std::fs::read_to_string(&Request_Path).map_err(|Each| {
		anyhow::anyhow!("request read {Request_Path}: {Each}")
	})?;

	let Request:crate::Bundle::Manifest::Request =
		serde_json::from_str(&Raw).map_err(|Each| {
			anyhow::anyhow!("request parse {Request_Path}: {Each}")
		})?;

	let Out = Options
		.Out
		.clone()
		.filter(|Each| !Each.is_empty())
		.or_else(|| {
			let Value = Request.OutDir.clone();

			(!Value.is_empty()).then_some(Value)
		})
		.ok_or_else(|| {
			anyhow::anyhow!(
				"WorkbenchBundle: --Out or request.outDir is required"
			)
		})?;

	let Manifest = crate::Bundle::Workbench::Fn(Request, Path::new(&Out))?;

	println!(
		"workbench-bundle\tmanifest={}\tfiles={}\tentry={}",
		Path::new(&Out).join("manifest.json").display(),
		Manifest.Files.len(),
		Manifest.Entry
	);

	Ok(())
}
