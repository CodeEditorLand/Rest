//! # Bundle::Workbench::Assets::Kind: the runtime assets worth copying
//!
//! ## Contract
//!
//! - `Fn(Relative: &str) -> Option<&'static str>`: the manifest kind of one
//!   compiled-tree-relative path when it is a runtime asset to copy (`css`,
//!   `worker`, `wasm`, `nls`, `product` or `asset`), or `None`.
//! - Refuses an absolute or escaping path as `None` (mechanism: segment check).
//!
//! ## Limits
//!
//! - It classifies by relative path and suffix only; it does not read the file.
//! - A worker is a JavaScript file whose name ends in `worker.js`,
//!   `workerMain.js` or `SharedWorker.js` (ASCII case-insensitive), matching
//!   the compiled worker entries Rest emits.
//! - NLS means `vs/nls.js` and the root `nls.*.js`/`nls.*.json` data files.
//! - `asset` is the workbench product icon
//!   `vs/workbench/browser/media/code-icon.svg`, the two theme-aware titlebar
//!   icons `titlebar-application-icon-dark.svg` and
//!   `titlebar-application-icon-light.svg`, and the generated browser
//!   credential bundle
//!   `vs/platform/agentHost/browser/agentHostCryptoModule.js`. The icons
//!   resolve relative to the bundle and carry the resolved variant's Land bytes
//!   (overlaid in the compiled tree by Maintain and by `Rewrite::Pass::Icon`);
//!   `agentHostCredentialSealing.ts` dynamically imports the crypto bundle by
//!   `FileAccess.asBrowserUri`, which resolves against the bundle mount in a
//!   bundled workbench.
//! - Built-in extensions (`extensions/**`) are deliberately not selected.

/// The manifest kind of one compiled-tree-relative path when it is a runtime
/// asset to copy, or `None`.
pub fn Fn(Relative:&str) -> Option<&'static str> {
	let Normalised = Hosted::Path::Slash::Fn(Relative);

	let Lower = Normalised.to_ascii_lowercase();

	if Lower.starts_with('/')
		|| Lower
			.split('/')
			.any(|Part| Part.is_empty() || Part == "." || Part == "..")
	{
		return None;
	}

	let Name = Lower.rsplit('/').next().unwrap_or("");

	if Lower.ends_with(".css") {
		return Some("css");
	}

	if Lower.ends_with(".wasm") {
		return Some("wasm");
	}

	if Lower == "vs/workbench/browser/media/code-icon.svg"
		|| Lower
			== "vs/workbench/browser/media/titlebar-application-icon-dark.svg"
		|| Lower
			== "vs/workbench/browser/media/titlebar-application-icon-light.svg"
		|| Lower == "vs/platform/agenthost/browser/agenthostcryptomodule.js"
	{
		return Some("asset");
	}

	if Name == "product.json" {
		return Some("product");
	}

	if Lower == "vs/nls.js" || Lower.starts_with("nls.") {
		if Lower.ends_with(".js") || Lower.ends_with(".json") {
			return Some("nls");
		}
	}

	if Lower.ends_with(".js") && Is_Worker(Name) {
		return Some("worker");
	}

	None
}

/// Whether a lowercase JavaScript file name is a worker entry.
fn Is_Worker(Name:&str) -> bool {
	Name.ends_with("worker.js") || Name.ends_with("workermain.js")
}
