//! # Bundle::ResourceTable::Classify: resource variant, runtime kind and hotness of one path
//!
//! ## Contract
//!
//! - `Fn(<Relative>) -> (Variant, Kind, MIME, Route)`: classifies one
//!   root-relative destination path. `Kind`, bare `MIME` and embedded `Route`
//!   come from `Bundle::AssetGraph::Classify::Fn` (the single asset
//!   classification owner); `Variant` adds the resource families on top: `nls`,
//!   `product`, `worker`, `codicon` (any path under `codicons/` or a
//!   `codicon.*` name), `theme` (`.json` under `themes/`), `webview`
//!   (`/webview-out/`, `/preview-out/` or `/webview/`) and otherwise the asset
//!   kind (`document`, `script`, `style`, `sourcemap`, `font`, `image`, `wasm`,
//!   `json` or `asset`).
//! - `Runtime_Kind(<Relative>) -> Option<&'static str>`: the runtime asset kind
//!   Rest mirrors into a workbench bundle (`css`, `worker`, `wasm`, `nls`,
//!   `product` or `asset`), or `None`. It refuses an absolute or escaping path,
//!   selects every `.css` and `.wasm` file, the NLS bundle files,
//!   `product.json`, worker entries and the four workbench media/credential
//!   assets; it never selects other scripts, JSON, fonts or built-in
//!   extensions.
//! - `Hot(<Relative>) -> bool`: whether the embedded asset manifest records the
//!   content SHA-256 for this path - every document, NLS bundle, product
//!   manifest and worker entry (classification-driven), plus the three
//!   workbench boot entries `Bundle::Workbench::Entries` declares.
//!
//! ## Limits
//!
//! - Pure path classification: it does not read the file, strip a query string,
//!   or verify the extension matches the bytes.
//! - The kind/MIME/route table is not a second extension list: extensions
//!   resolve through `AssetGraph::Classify` and only the path-name rules
//!   (`nls`, `product`, `worker`, `codicon`, `theme`, `webview`) are checked
//!   separately.

/// The resource variant, asset kind, bare MIME type and embedded route of one
/// destination path.
pub fn Fn(
	Relative:&str,
) -> (Variant, &'static str, &'static str, &'static str) {

	let (Kind, MIME, Route) = crate::Bundle::AssetGraph::Classify::Fn(Relative);

	let Variant = Variant_Of(Relative, Kind);

	(Variant, Kind, MIME, Route)
}

/// The resource variant of one path and its asset kind.
pub fn Variant_Of(Relative:&str, Kind:&str) -> Variant {

	let Normalised = Hosted::Path::Slash::Fn(Relative);

	let Lower = Normalised.to_ascii_lowercase();

	let Name = Lower.rsplit('/').next().unwrap_or("");

	if Kind == "nls" {
		return Variant::NLS;
	}

	if Kind == "product" {
		return Variant::Product;
	}

	if Kind == "worker" {
		return Variant::Worker;
	}

	if Lower.contains("/codicons/") || Name.starts_with("codicon.") {
		return Variant::Codicon;
	}

	if Lower.contains("/themes/") && Lower.ends_with(".json") {
		return Variant::Theme;
	}

	if Lower.contains("/webview-out/")

		|| Lower.contains("/preview-out/")

		|| Lower.contains("/webview/")

	{
		return Variant::Webview;
	}

	match Kind {
		"document" => Variant::Document,

		"script" => Variant::Script,

		"style" => Variant::Style,

		"sourcemap" => Variant::Sourcemap,

		"font" => Variant::Font,

		"image" => Variant::Image,

		"wasm" => Variant::WASM,

		"json" => Variant::JSON,

		_ => Variant::Asset,
	}
}

/// The manifest kind of one compiled-tree-relative path when it is a runtime
/// asset to copy, or `None`.
pub fn Runtime_Kind(Relative:&str) -> Option<&'static str> {

	let Normalised = Hosted::Path::Slash::Fn(Relative);

	let Lower = Normalised.to_ascii_lowercase();

	if Lower.starts_with('/')

		|| Lower
			.split('/')
			.any(|Part| Part.is_empty() || Part == "." || Part == "..")

	{
		return None;
	}

	let (Kind, ..) = crate::Bundle::AssetGraph::Classify::Fn(&Normalised);

	match Kind {
		"nls" => Some("nls"),

		"product" => Some("product"),

		"worker" => Some("worker"),

		"wasm" => Some("wasm"),

		"style" if Lower.ends_with(".css") => Some("css"),

		_ => {
			if Lower == "vs/workbench/browser/media/code-icon.svg"
				|| Lower
					== "vs/workbench/browser/media/titlebar-application-icon-dark.svg"
				|| Lower
					== "vs/workbench/browser/media/titlebar-application-icon-light.svg"
				|| Lower
					== "vs/platform/agenthost/browser/agenthostcryptomodule.js"
			{
				Some("asset")
			} else {
				None
			}
		},
	}
}

/// Whether the embedded asset manifest records the content SHA-256 of one
/// relative path.
pub fn Hot(Relative:&str) -> bool {

	let (Kind, ..) = crate::Bundle::AssetGraph::Classify::Fn(Relative);

	if matches!(Kind, "document" | "nls" | "product" | "worker") {
		return true;
	}

	let Lower = Hosted::Path::Slash::Fn(Relative).to_ascii_lowercase();

	[
		crate::Bundle::Workbench::Entries::Electron::Const,

		crate::Bundle::Workbench::Entries::Browser::Const,

		crate::Bundle::Workbench::Entries::Sessions::Const,
	]
	.iter()
	.any(|Entry| {
		Lower == format!("static/application/{Entry}").to_ascii_lowercase()
	})
}

use super::Model::Variant;
