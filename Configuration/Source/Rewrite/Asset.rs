//! # Rewrite::Asset: extension asset URIs served from the https dev origin
//!
//! ## Contract
//!
//! - `Files(Root, Skip) -> Report`: rewrites the one owned module
//!   `vs/base/common/network.js` under `Root` so `FileAccessImpl.uriToBrowserUri`
//!   returns the dev origin's `https://` URL for a `file:` URI under the Rest
//!   builtin-extensions tree (`/Static/extensions/...`) or the user extensions
//!   root (`/Local/extensions/...`) when the page itself is `https:` (the live
//!   dev server). WebKit blocks `vscode-file://` subresources (the Seti icon
//!   font, extension icons and styles) as mixed content on an `https:` page, so
//!   those assets fail to load unless they are served from the page's own https
//!   origin; the dev server mounts both roots.
//! - `MUST` be marker-guarded (`/* LAND_ASSET_HTTPS */`) and idempotent: a
//!   module that already carries the marker, or does not carry the compiled
//!   `vscode-file` conversion anchor, is reported `Unchanged`.
//! - Refuses a missing module or a skip by returning `Report::default()`.
//!
//! ## Limits
//!
//! - Maps only the two extension roots the dev server mounts (`Static/extensions`
//!   and `Local/extensions`); any other `file:` URI keeps its `vscode-file://`
//!   conversion and stays blocked on an `https:` page.
//! - Embedded (`tauri:`/`http:`) pages keep the `vscode-file://` conversion.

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
const Marker:&str = "/* LAND_ASSET_HTTPS */";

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
		"		{Marker}\n\
		// On an https page WebKit blocks `vscode-file://` subresources as\n\
		// mixed content (the Seti icon font, extension icons and styles);\n\
		// serve the extension roots from the page origin.\n\
		if (uri.scheme === Schemas.file && typeof globalThis.location === \"object\" && globalThis.location && globalThis.location.protocol === \"https:\") {{\n\
			const __LandExtensionAt = uri.path.indexOf(\"{Tree}\");\n\
			if (__LandExtensionAt >= 0) {{\n\
				return URI.parse(globalThis.location.origin + \"{Mount}\" + uri.path.slice(__LandExtensionAt + \"{Tree}\".length));\n\
			}}\n\
			const __LandUserAt = uri.path.indexOf(\"{User}\");\n\
			if (__LandUserAt >= 0) {{\n\
				return URI.parse(globalThis.location.origin + \"{UserMount}\" + uri.path.slice(__LandUserAt + \"{User}\".length));\n\
			}}\n\
		}}\n\
{Original}",
		Marker = Marker,

		Tree = Tree,

		Mount = Mount,

		User = User,

		UserMount = UserMount,

		Original = Original,
	);

	let Next = Text.replacen(Original, &Replacement, 1);

	if std::fs::write(&Path, Next).is_ok() {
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
				"{Original}platform.isNative) {{\n			return uri;\n		}}\n",
				Original = Original,
			),
		)
		.expect("write");

		let First = Files(&Dir, false);

		assert_eq!(First.Written.len(), 1, "first pass writes the module");

		let Text = std::fs::read_to_string(&Path).expect("read");

		assert!(Text.contains(Marker), "marker present");

		assert!(Text.contains(Mount), "the dev-server mount is named");

		let Second = Files(&Dir, false);

		assert_eq!(Second.Written.len(), 0, "second pass is a no-op");

		assert_eq!(Second.Unchanged, 1);

		let _ = std::fs::remove_dir_all(&Dir);
	}
}
