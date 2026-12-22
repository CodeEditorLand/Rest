//! # Artifact::Server: the tree the node server serves
//!
//! ## Contract
//!
//! - `Fn(&Layout::Struct) -> Result<()>`: realises the declared server
//!   placements in order, prints each outcome, and returns an error when any
//!   candidate did not realise.
//! - `Candidate::Fn(&Layout::Struct) -> Vec<Candidate>`: the declared
//!   placements - built-in extensions, `product.json`, `package.json`,
//!   `resources/server`, the codicon font, `xterm` under `node_modules.asar/`,
//!   and `serve.js` - with `serve.js` filtered out when the product does not
//!   serve.
//! - `MUST` derive every destination from the one `Layout`.
//! - Refuses a candidate reported as missing, conflicting or refused
//!   (mechanism: `anyhow::Result` and `anyhow::bail!`).
//!
//! ## Limits
//!
//! - Built-in extension sources are copied as-is; their `src/` TypeScript is
//!   not compiled into `dist/`, so language features that need a build do not
//!   activate.
//! - Placement is not transactional: candidates before the failure stay on
//!   disk.
//!
//! Schema index: `Server` declares the operation and its one child,
//! `Candidate`.

pub mod Candidate {
	//! # Artifact::Server::Candidate: the placements the server tree needs
	//!
	//! ## Contract
	//!
	//! - `Excluded() -> Vec<String>`: reads the `BuiltIn` family's patterns,
	//!   stripping a leading `/extensions/`.
	//! - `Mirror(&Layout::Struct, &str, bool, Vec<String>) -> Candidate`:
	//!   builds a placement whose destination mirrors its source under the
	//!   target tree, with `Force` fixed at true.
	//! - `Fn(&Layout::Struct) -> Vec<Candidate>`: the declared placements, in
	//!   order, with `serve.js` filtered out when the product does not serve
	//!   (the destination is compared with `/` separators).
	//! - `MUST` derive every destination from the one `Layout` and read the
	//!   `BuiltIn` exclusion family rather than a local copy.
	//! - Refuses a differently-named destination: `Mirror` takes one relative
	//!   path and derives both sides (mechanism: constructor shape).
	//!
	//! ## Limits
	//!
	//! - It locates the codicon font and xterm package by checking candidate
	//!   paths on disk; when neither exists it falls back to the first path
	//!   rather than reporting an error.

	use crate::{Artifact::Candidate, Layout};

	/// Extensions this product does not ship, read from the `BuiltIn` family.
	pub fn Excluded() -> Vec<String> {
		crate::Exclude::Family::Fn()
			.into_iter()
			.filter(|Each| Each.Identity == "BuiltIn")
			.flat_map(|Each| {
				Each.Patterns.iter().map(|Pattern| {
					Pattern.trim_start_matches("/extensions/").to_string()
				})
			})
			.collect()
	}

	/// One placement whose destination mirrors its source: the same relative
	/// path under the target tree.
	///
	/// Four of the six placements are exactly this, and each wrote the relative
	/// path twice - once under the dependency, once under the target. The two
	/// sides are not independent facts: a placement that read `product.json`
	/// from one directory and wrote a differently-named file to the other is
	/// the bug this shape cannot express.
	///
	/// `Force` is fixed at true: a placement that refuses to overwrite would
	/// leave the previous build's file in a tree the compile just rewrote.
	pub fn Mirror(
		Paths:&Layout::Struct,

		Relative:&str,

		Recursive:bool,

		Exclude:Vec<String>,
	) -> Candidate {
		Candidate {
			Exclude,

			Force:true,

			From:Join!(Paths.Dependency, Relative),

			Recursive,

			To:Join!(Paths.Target, Relative),
		}
	}

	/// The declared placements, in order.
	pub fn Fn(Paths:&Layout::Struct) -> Vec<Candidate> {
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
		// places it in Rest's own `node_modules` when declared directly. Placing
		// it in the tree makes the served root self-contained - what upstream's
		// `installvscodemodules` did for the same reason. Same layout rule as
		// the font: Rest-local first, then workspace root.
		let Xterms =
			["node_modules/@xterm/xterm", "../../node_modules/@xterm/xterm"];

		vec![
			// The built-in extensions. `extensions/`, not `.build/extensions`:
			// the latter is the Editor's own `gulp compile-extensions-build`
			// product and is gitignored, so it does not exist on a clean
			// clone.
			//
			// The built-in extensions arrive as source on a clean tree. The
			// per-file `out/` entries are compiled by `Extension::Compile`
			// after placement (from `src/` / `client/src/`); `dist/` bundles
			// are carried as-is and counted, not guessed at.
			Mirror(Paths, Paths.Extension, true, Excluded()),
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
				From:Fonts
					.iter()
					.find(|Each| std::path::Path::new(Each).exists())
					.unwrap_or(&Fonts[0])
					.to_string(),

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
				From:Xterms
					.iter()
					.find(|Each| std::path::Path::new(Each).exists())
					.unwrap_or(&Xterms[0])
					.to_string(),

				To:format!("{}/node_modules.asar/@xterm/xterm", Paths.Target),

				Recursive:true,

				Force:true,

				Exclude:vec![],
			},
			// The entry. `server-main.js` needs `globalThis._VSCODE_FILE_ROOT`
			// before anything loads: `vs/base/common/network.js` throws
			// `Cannot determine URI for module id!` without it, and
			// `webClientServer.js` computes `APP_ROOT` from that call at
			// module scope - so the web client never initialises and every
			// path answers 404 while the server sits there listening. Only
			// `bootstrap-esm.js` sets it, and that file boots the browser
			// entry, not the server.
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
		// owning IPC; placing an entry nothing starts would be a file that
		// exists to mislead. One difference, expressed where the difference
		// lives.
		.filter(|Each| {
			!Each.To.replace('\\', "/").ends_with("/serve.js")
				|| crate::Server::Product().Serves()
		})
		.collect()
	}
}

use anyhow::Result;

use crate::{
	Artifact::{self, Outcome},
	Layout,
};

/// Realise the server tree's placements, in order.
pub fn Fn(Paths:&Layout::Struct) -> Result<()> {
	let List = Candidate::Fn(Paths);

	let mut Placed = 0usize;

	let mut Unchanged = 0usize;

	let mut Failed = 0usize;

	for Each in &List {
		match Artifact::Fn(std::slice::from_ref(Each)) {
			Outcome::Published(One) => {
				Placed += 1;

				println!("published\t{}\t{}", One.From, One.To);
			},

			Outcome::Unchanged(One) => {
				Unchanged += 1;

				println!("unchanged\t{}\t{}", One.From, One.To);
			},

			Outcome::Conflict(One) => {
				Failed += 1;

				println!("conflict\t{}\t{}", One.From, One.To);
			},

			Outcome::Missing => {
				Failed += 1;

				println!("missing\t\t{}", Each.To);
			},

			Outcome::Refused(Why) => {
				Failed += 1;

				println!("refused\t\t{}\t{}", Each.To, Why);
			},
		}
	}

	println!(
		"\nArtifact: {} published, {} unchanged, {} failed",
		Placed, Unchanged, Failed
	);

	match Failed == 0 {
		true => Ok(()),

		false => {
			anyhow::bail!("{} artifact candidate(s) did not realise", Failed)
		},
	}
}
