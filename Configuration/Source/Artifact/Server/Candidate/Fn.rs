//! # Artifact::Server::Candidate::Fn: the declared placements, in order

/// The declared placements, in order.
pub fn Fn(Paths: &Layout::RestLayoutRow) -> Vec<Candidate> {

	// Rest declares `@vscode/codicons` and `@xterm/xterm` directly, so a
	// standard pnpm/npm install places them in Rest's own `node_modules`
	// (the first candidate, resolved from the Element/Rest working
	// directory). The workspace-root candidate remains for hoisted
	// installs; both are legitimate layouts, so the first that exists wins.
	let Fonts = [
		"node_modules/@vscode/codicons/dist/codicon.ttf",

		"../../node_modules/@vscode/codicons/dist/codicon.ttf",
	];

	// The first candidate is also the fallback: a layout that holds neither
	// is already broken, and naming it once means the two cannot drift.

	// The xterm package: the desktop workbench loads it through
	// `importAMDNodeModule('@xterm/xterm', 'lib/xterm.js')`, which resolves
	// under `node_modules.asar/` relative to the served root. Rest declares
	// the xterm addons (`@xterm/addon-serialize`,
	// `@xterm/addon-unicode11`), whose peer is `@xterm/xterm`, so pnpm
	// places it in Rest's own `node_modules` when declared directly.
	// Placing it in the tree makes the served root self-contained - what
	// upstream's `installvscodemodules` did for the same reason. Same
	// layout rule as the font: Rest-local first, then workspace root.
	let Xterms =
		["node_modules/@xterm/xterm", "../../node_modules/@xterm/xterm"];

	let List: Vec<Candidate> = vec![
		// The built-in extensions. `extensions/`, not `.build/extensions`:
		// the latter is the Editor's own `gulp compile-extensions-build`
		// product and is gitignored, so it does not exist on a clean
		// clone.
		//
		// The built-in extensions arrive as source on a clean tree. The
		// per-file `out/` entries are compiled by `Extension::Compile::Fn`
		// after placement (from `src/` / `client/src/`); `dist/` bundles
		// are carried as-is and counted, not guessed at.
		// The exclusions are extension names (`copilot`, `npm`, ...). The
		// copy filter treats a bare pattern as a substring of the relative
		// path, so bare names would also drop nested source files such as
		// `typescript-language-features/src/.../copilot.ts` and
		// `terminal-suggest/src/completions/npm.ts`. A trailing slash makes
		// them segment exclusions and keeps the extension directories out
		// without dropping their contents.
		Mirror(
			Paths,

			Paths.Extension,

			true,

			Excluded().into_iter().map(|Name| format!("{Name}/")).collect(),
		),

		// The bootstraps require these: `bootstrap-meta.js` does
		// `require("../product.json")` and `require("../package.json")`
		// because the compile leaves the
		// `BUILD_INSERT_PRODUCT_CONFIGURATION` placeholders unsubstituted,
		// so the fallback branch is the one that runs.
		Mirror(Paths, "product.json", false, vec![]),

		Mirror(Paths, "package.json", false, vec![]),

		// The server's own resources: the manifest, icons and favicon its
		// HTML references at `/static/resources/server/...`. They live at
		// the dependency's root, not in `src`, so no compile produces
		// them.
		Mirror(Paths, "resources/server", true, vec![]),

		// The icon font. It is the one binary the dependency's source does
		// not contain: `codicon.css` declares `@font-face { src:
		// url("./codicon.ttf") }` and the glyphs ship only in the
		// `@vscode/codicons` package (declared as `@vscode/codicons` in
		// Rest's dependencies, so it is installed once at the workspace
		// root like every other package). Without it the workbench loads,
		// styles correctly, and shows no icons at all.
		Candidate {
			From: Fonts
				.iter()
				.find(|Each| std::path::Path::new(Each).exists())
				.unwrap_or(&Fonts[0])
				.to_string(),

			To: format!(
				"{}/{}/vs/base/browser/ui/codicons/codicon/codicon.ttf",

				Paths.Target, Paths.Out
			),

			Recursive: false,

			Force: true,

			Exclude: vec![],
		},

		// xterm under `node_modules.asar/`: the path the desktop
		// workbench's `importAMDNodeModule` resolves against the served
		// root. Placed from the hoisted package; see `Xterm` above.
		Candidate {
			From: Xterms
				.iter()
				.find(|Each| std::path::Path::new(Each).exists())
				.unwrap_or(&Xterms[0])
				.to_string(),

			To: format!("{}/node_modules.asar/@xterm/xterm", Paths.Target),

			Recursive: true,

			Force: true,

			Exclude: vec![],
		},

		// The entry. `server-main.js` needs `globalThis._VSCODE_FILE_ROOT`
		// before anything loads: `vs/base/common/network.js` throws
		// `Cannot determine URI for module id!` without it, and
		// `webClientServer.js` computes `APP_ROOT` from that call at
		// module scope - so the web client never initialises and every
		// path answers 404 while the server sits there listening. Only
		// `bootstrap-esm.js` sets it, and that file boots the browser
		// entry, not the server. The entry is authored and compiled from
		// `Artifact/Server/Serve.ts`, then carried as an inline candidate.
		Candidate {
			From: format!(
				"{}{}",

				crate::Artifact::Model::DataPrefix::Const,

				include_str!(concat!(
					env!("OUT_DIR"),

					"/Artifact/Server/Serve.js"
				))
			)
			.to_string(),

			To: Join!(Paths.Target, "serve.js"),

			Recursive: false,

			Force: true,

			Exclude: vec![],
		},
	]
	.into_iter()

	// `serve.js` is the node server's entry, so it belongs to the trees the
	// server owns: every `Product=Server` tree plus the `Remote` and
	// `Headless` routes whose runtime starts this Node server from the tree
	// (`Server::Gate::Serve`). A plain static tree is served by the webview
	// with the shell owning IPC; placing an entry nothing starts would be a
	// file that exists to mislead. One difference, expressed where the
	// difference lives.
	.filter(|Each| {
		!Hosted::Path::Slash::Fn(&Each.To).ends_with("/serve.js")

			|| crate::Server::Gate::Serve::Fn()
	})
	.collect();

	// The upstream browser automation
	// (`test/automation/src/playwrightBrowser.ts`) launches `<codePath>/bin/
	// <serverApplicationName>.cmd` on Windows and `<codePath>/bin/
	// <serverApplicationName>` elsewhere, where the name comes
	// from `<codePath>/product.json`. Emit the launcher beside `serve.js` for
	// every server-serving tree so the unchanged upstream web smoke can start
	// the packaged server. The packaged `product.json` is either the merged
	// Land identity (`ProductServerApplicationName`, `fiddee-server`) or the
	// upstream fallback (`code-server-oss`); cover both and the declared name.
	let mut Names: Vec<String> =
		vec![String::from("code-server-oss"), String::from("fiddee-server")];

	if let Some(Declared) =
		Hosted::Environment::Read::String("ProductServerApplicationName")

	{
		let Declared = Declared.trim().to_string();

		if !Declared.is_empty() {
			Names.push(Declared);
		}
	}

	Names.sort();

	Names.dedup();

	let Windows = include_str!("../Bin/Windows.cmd")
		.replace("\r\n", "\n")
		.replace('\n', "\r\n");

	let Posix = include_str!("../Bin/Posix.template");

	let mut Wrappers: Vec<Candidate> = Vec::new();

	if crate::Server::Gate::Serve::Fn() {
		for Name in Names {
			Wrappers.push(Candidate {
				From: format!(
					"{}{}",

					crate::Artifact::Model::DataPrefix::Const,

					Windows
				),

				To: format!("{}/bin/{Name}.cmd", Paths.Target),

				Recursive: false,

				Force: true,

				Exclude: vec![],
			});

			Wrappers.push(Candidate {
				From: format!(
					"{}{}",

					crate::Artifact::Model::DataPrefix::Const,

					Posix
				),

				To: format!("{}/bin/{Name}", Paths.Target),

				Recursive: false,

				Force: true,

				Exclude: vec![],
			});
		}
	}

	List.into_iter().chain(Wrappers).collect()
}

use crate::{
	Artifact::Model::Candidate::ModelCandidateRow as Candidate,
	Layout,
};

use super::{Excluded::Fn as Excluded, Mirror::Fn as Mirror};
