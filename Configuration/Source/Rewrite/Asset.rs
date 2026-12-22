//! # Rewrite::Asset: extension asset URIs served from the https dev origin
//!
//! ## Contract
//!
//! - `Files(Root, Skip) -> Report`: rewrites the one owned module
//!   `vs/base/common/network.js` under `Root` so `FileAccessImpl.uriToBrowserUri`
//!   returns the page origin's `http(s)://` URL for a built-in extension asset
//!   under the Rest builtin-extensions tree, the virtual `/Static/extensions/`
//!   mount, or (on HTTPS pages) the user extensions root (`/Local/extensions/`).
//!   WebKit blocks `vscode-file://` subresources as mixed content on HTTPS, and
//!   Chromium/WebView2 blocks custom-scheme fonts as non-CORS requests on both
//!   HTTP and HTTPS; serving the mounted extension roots from the page origin
//!   avoids both failures.
//! - `MUST` be marker-guarded (`/* LAND_ASSET_ORIGIN */`) and idempotent: a
//!   module that already carries the marker, or does not carry the compiled
//!   `vscode-file` conversion anchor, is reported `Unchanged`.
//! - Refuses a missing module or a skip by returning `Report::default()`.
//!
//! ## Limits
//!
//! - Maps only the mounted extension roots (`Static/extensions` on HTTP/HTTPS
//!   pages, and `Local/extensions` on HTTPS dev pages); any other `file:` URI
//!   keeps its `vscode-file://` conversion.
//! - The Tauri localhost plugin serves `Static/extensions` from the embedded
//!   frontend; user extensions under `/Local/extensions` remain on the dev
//!   server mount.

use std::path::{Path, PathBuf};

/// What the asset-scheme pass wrote.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
	/// The module whose bytes were changed.
	pub Written:Vec<PathBuf>,

	/// The module that already carried the marker (or lacked the original).
	pub Unchanged:usize,
}

/// The marker the rewritten conversion carries.
const Marker:&str = "/* LAND_ASSET_ORIGIN */";

/// The compiled `vscode-file` conversion anchor in `network.js`.
const Original:&str = "\t\t// Convert to `vscode-file` resource..\n\t\tif (uri.scheme === Schemas.file && ";

/// The path segment the Rest builtin-extensions tree sits under.
const Tree:&str = "/Element/Rest/Target/Microsoft/VSCode/extensions/";

/// The dev-server URL prefix that mounts the same tree.
const Mount:&str = "/Static/extensions/";

/// The user extensions root path segment (`$HOME/.fcd/extensions/`).
const User:&str = "/.fcd/extensions/";

/// The dev-server URL prefix that mounts the user extensions root.
const UserMount:&str = "/Local/extensions/";

/// Rewrite `network.js` under `Root` so extension assets load from the https
/// dev origin instead of `vscode-file://`.
pub fn Files(Root:&Path, Skip:bool) -> Report {
	if Skip {
		return Report::default();
	}

	let Path = Root.join("vs/base/common/network.js");

	let Ok(Text) = std::fs::read_to_string(&Path) else {
		return Report::default();
	};

	if Text.contains(Marker) {
		return Report { Written:Vec::new(), Unchanged:1 };
	}

	if !Text.contains(Original) {
		return Report { Written:Vec::new(), Unchanged:1 };
	}

	let Replacement = format!(
		r#"		{Marker}
		// Extension fonts/icons/styles must use the page's HTTP(S) origin:
		// WebKit blocks `vscode-file://` as mixed content on HTTPS, while
		// Chromium/WebView2 blocks custom-scheme fonts as non-CORS requests.
		if ((uri.scheme === Schemas.file || uri.scheme === Schemas.vscodeFileResource) && typeof globalThis.location === "object" && globalThis.location && /^https?:$/.test(globalThis.location.protocol)) {{
			const __LandPath = uri.path.replace(/\\/g, "/");
			const __LandExtensionAt = __LandPath.indexOf("{Tree}");
			if (__LandExtensionAt >= 0) {{
				return URI.parse(globalThis.location.origin + "{Mount}" + __LandPath.slice(__LandExtensionAt + "{Tree}".length));
			}}
			const __LandStaticAt = __LandPath.indexOf("{Mount}");
			if (__LandStaticAt >= 0) {{
				return URI.parse(globalThis.location.origin + __LandPath.slice(__LandStaticAt));
			}}
			if (globalThis.location.protocol === "https:") {{
				const __LandUserAt = __LandPath.indexOf("{User}");
				if (__LandUserAt >= 0) {{
					return URI.parse(globalThis.location.origin + "{UserMount}" + __LandPath.slice(__LandUserAt + "{User}".length));
				}}
			}}
		}}
{Original}"#,
		Marker = Marker,
		Tree = Tree,
		Mount = Mount,
		User = User,
		UserMount = UserMount,
		Original = Original,
	);

	if std::fs::write(&Path, Text.replacen(Original, &Replacement, 1)).is_ok() {
		Report { Written:vec![Path], Unchanged:0 }
	} else {
		Report::default()
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	/// The pass rewrites once, then reports the module unchanged.
	#[test]
	fn network_asset_uri_rewritten_once() {
		let Dir = std::env::temp_dir()
			.join(format!("rest-asset-rewrite-{}", std::process::id()));

		let Path = Dir.join("vs/base/common/network.js");

		let _ = std::fs::remove_dir_all(&Dir);

		std::fs::create_dir_all(Path.parent().expect("parent")).expect("mkdir");

		std::fs::write(
			&Path,
			format!(
				"{Original}platform.isNative) {{\n\t\t\treturn uri;\n\t\t}}\n",
				Original = Original,
			),
		)
		.expect("write");

		assert_eq!(
			Files(&Dir, false).Written.len(),
			1,
			"first pass writes the module"
		);

		let Text = std::fs::read_to_string(&Path).expect("read");

		assert!(Text.contains(Marker), "marker present");

		assert!(Text.contains(Mount), "the dev-server mount is named");

		assert!(
			Text.contains("Schemas.vscodeFileResource"),
			"custom-scheme assets are remapped as well as file URIs"
		);

		assert!(
			Text.contains("/^https?:$/"),
			"HTTP localhost origins are covered, not only HTTPS"
		);

		let Second = Files(&Dir, false);

		assert_eq!(Second.Written.len(), 0, "second pass is a no-op");

		assert_eq!(Second.Unchanged, 1);

		let _ = std::fs::remove_dir_all(&Dir);
	}
}
