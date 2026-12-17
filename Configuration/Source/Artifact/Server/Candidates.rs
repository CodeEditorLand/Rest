//! # Artifact::Server::Candidates: the placements the server tree needs
//!
//! ## What this is
//!
//! The declared candidate list: the built-in extensions, the product and
//! package descriptors, the server's own resources, the codicon font, the
//! xterm package under `node_modules.asar/`, and the `serve.js` entry that
//! sets `globalThis._VSCODE_FILE_ROOT`.
//!
//! ## Why it exists
//!
//! Every source is tracked source in the dependency - the authority upstream
//! itself reads - so none of this depends on the dependency having been built
//! first, and none of it reads a sibling Element. The list is data: the
//! realisation loop lives in `Artifact::Server`, and a placement is a value
//! that can be read without running it.
//!
//! ## What it refuses
//!
//! - A second layout: every destination is derived from the one `Layout`.
//! - A placement whose destination mirrors a differently-named source: `Mirror`
//!   names the relative path once and derives both sides.
//! - A list that disagrees with the `BuiltIn` exclusion family: `Excluded`
//!   reads the family, never its own copy.

use crate::{Artifact::Candidate, Layout};

/// Extensions this product does not ship, read from the `BuiltIn` family.
/// The placement used to carry its own list; the two disagreed in both
/// directions.
pub fn Excluded() -> Vec<String> {
	crate::Exclude::Families::Fn()
		.into_iter()
		.filter(|Each| Each.Identity == "BuiltIn")
		.flat_map(|Each| {
			Each.Patterns.iter().map(|Pattern| {
				Pattern.trim_start_matches("/extensions/").to_string()
			})
		})
		.collect()
}

/// One placement whose destination mirrors its source: the same relative path
/// under the target tree.
///
/// Four of the six placements are exactly this, and each wrote the relative
/// path twice - once under the dependency, once under the target. The two
/// sides are not independent facts: a placement that read `product.json` from
/// one directory and wrote a differently-named file to the other is the bug
/// this shape cannot express.
///
/// `Force` is fixed at true: a placement that refuses to overwrite would leave
/// the previous build's file in a tree the compile just rewrote.
pub fn Mirror(
	Paths:&Layout::Struct,

	Relative:&str,

	Recursive:bool,

	Exclude:Vec<String>,
) -> Candidate {
	Candidate {
		From:Join!(Paths.Dependency, Relative),

		To:Join!(Paths.Target, Relative),

		Recursive,

		Force:true,

		Exclude,
	}
}

/// The declared placements, in order.
pub fn Fn(Paths:&Layout::Struct) -> Vec<Candidate> {
	// The font's location depends on how the workspace is hoisted: pnpm with
	// `hoist=true` (this repo's `.npmrc`) puts a package at the workspace root,
	// while an unhoisted install puts it in Output's own `node_modules`. Both
	// are legitimate layouts, so the first that exists wins instead of a path
	// that only holds for one of them.
	let Fonts = [
		"node_modules/@vscode/codicons/dist/codicon.ttf",
		"../../node_modules/@vscode/codicons/dist/codicon.ttf",
	];

	// The first candidate is also the fallback: a layout that holds neither is
	// already broken, and naming it once means the two cannot drift.
	let Font = Fonts
		.iter()
		.find(|Each| std::path::Path::new(Each).exists())
		.unwrap_or(&Fonts[0])
		.to_string();

	// The xterm package: the desktop workbench loads it through
	// `importAMDNodeModule('@xterm/xterm', 'lib/xterm.js')`, which resolves
	// under `node_modules.asar/` relative to the served root. Rest declares
	// the xterm addons (`@xterm/addon-serialize`, `@xterm/addon-unicode11`),
	// whose peer is `@xterm/xterm`, so pnpm hoists the package to the
	// workspace root. Placing it in the tree makes the served root
	// self-contained - what upstream's `installvscodemodules` did for the
	// same reason. Same hoisting caveat as the font: either layout wins.
	let Xterms =
		["node_modules/@xterm/xterm", "../../node_modules/@xterm/xterm"];

	let Xterm = Xterms
		.iter()
		.find(|Each| std::path::Path::new(Each).exists())
		.unwrap_or(&Xterms[0])
		.to_string();

	vec![
		// The built-in extensions. `extensions/`, not `.build/extensions`: the
		// latter is the Editor's own `gulp compile-extensions-build` product
		// and is gitignored, so it does not exist on a clean clone.
		//
		// KNOWN GAP: after a clean, none of the extension directories carries
		// a built `dist/`; 33 have `src/` that upstream compiles into one.
		// Those arrive as source, so their language features do not activate.
		// Compiling `extensions/*/src` is Rest's job - they are TypeScript -
		// and it is not implemented.
		Mirror(Paths, Paths.Extension, true, Excluded()),
		// The bootstraps require these: `bootstrap-meta.js` does
		// `require("../product.json")` and `require("../package.json")`
		// because the compile leaves the `BUILD_INSERT_PRODUCT_CONFIGURATION`
		// placeholders unsubstituted, so the fallback branch is the one that
		// runs.
		Mirror(Paths, "product.json", false, vec![]),
		Mirror(Paths, "package.json", false, vec![]),
		// The server's own resources: the manifest, icons and favicon its HTML
		// references at `/static/resources/server/...`. They live at the
		// dependency's root, not in `src`, so no compile produces them.
		Mirror(Paths, "resources/server", true, vec![]),
		// The icon font. It is the one binary the dependency's source does not
		// contain: `codicon.css` declares `@font-face { src:
		// url("./codicon.ttf") }` and the glyphs ship only in the
		// `@vscode/codicons` package (declared as `@vscode/codicons` in
		// Output's dependencies, so it is installed once at the workspace root
		// like every other package). Without it the workbench loads, styles
		// correctly, and shows no icons at all.
		Candidate {
			From:Font,

			To:format!(
				"{}/{}/vs/base/browser/ui/codicons/codicon/codicon.ttf",
				Paths.Target, Paths.Out
			),

			Recursive:false,

			Force:true,

			Exclude:vec![],
		},
		// xterm under `node_modules.asar/`: the path the desktop
		// workbench's `importAMDNodeModule` resolves against the served
		// root. Placed from the hoisted package; see `Xterm` above.
		Candidate {
			From:Xterm,

			To:format!("{}/node_modules.asar/@xterm/xterm", Paths.Target),

			Recursive:true,

			Force:true,

			Exclude:vec![],
		},
		// The entry. `server-main.js` needs `globalThis._VSCODE_FILE_ROOT`
		// before anything loads: `vs/base/common/network.js` throws
		// `Cannot determine URI for module id!` without it, and
		// `webClientServer.js` computes `APP_ROOT` from that call at module
		// scope - so the web client never initialises and every path answers
		// 404 while the server sits there listening. Only `bootstrap-esm.js`
		// sets it, and that file boots the browser entry, not the server.
		Candidate {
			From:"data:text/javascript,globalThis._VSCODE_FILE_ROOT = \
			      import.meta.dirname + \"/out\"; await \
			      import(\"./out/server-main.js\");"
				.to_string(),

			To:Join!(Paths.Target, "serve.js"),

			Recursive:false,

			Force:true,

			Exclude:vec![],
		},
	]
	.into_iter()
	// `serve.js` is the node server's entry, so it belongs to the Server
	// product only. A static tree is served by the webview with the shell
	// owning IPC; placing an entry nothing starts would be a file that exists
	// to mislead. One difference, expressed where the difference lives.
	.filter(|Each| {
		!Each.To.ends_with("/serve.js") || crate::Server::Product().Serves()
	})
	.collect()
}
