//! # Rewrite::Pass::Asset::Files

use std::path::Path;
use std::path::PathBuf;
use crate::Rewrite::Pass::Asset::Report::Struct as Report;
use crate::Rewrite::Pass::Asset::Marker::Const as Marker;
use crate::Rewrite::Pass::Asset::Original::Const as Original;
use crate::Rewrite::Pass::Asset::Tree::Const as Tree;
use crate::Rewrite::Pass::Asset::Mount::Const as Mount;
use crate::Rewrite::Pass::Asset::User::Const as User;
use crate::Rewrite::Pass::Asset::UserMount::Const as UserMount;


/// Rewrite `network.js` under `Root` so extension assets load from the https
/// dev origin instead of `vscode-file://`.
pub fn Fn(Root:&Path, Skip:bool) -> Report {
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
