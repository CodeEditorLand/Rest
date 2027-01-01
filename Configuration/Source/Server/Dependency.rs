//! # Server::Dependency: the runtime packages the compiled tree references
//!
//! ## Contract
//!
//! - `Fn(Paths: &Layout::RestLayoutRow, Out: &str) -> anyhow::Result<Vec<(String,
//!   String)>>`: reads `Paths.Dependency/package.json`, scans every `.js` file
//!   under `<Out>/vs` via `Server::File::Fn`, and returns each referenced bare
//!   package with its declared version range or an empty string when
//!   undeclared, sorted by package name. Packages declared under Rest's own
//!   manifest `landWorkbenchAssets` are always included (side `Webview`): the
//!   workbench loads them by URL under `<node_modules>/<name>/...` rather than
//!   through a bare import specifier, so the AST scan cannot see them, yet they
//!   must be placed in the tree's root `node_modules`.
//! - `MUST` take specifiers from the AST via `Reach::Specifiers::Fn`, not from
//!   a text scan (mechanism: OXC `Visit`).
//! - `MUST` skip relative or absolute paths, Node builtins (`node:` stripped)
//!   and `electron` (mechanism: `Package` returning `None` and `Is_Builtin`
//!   check).
//! - `MUST` skip a package the upstream manifest declares only under
//!   `devDependencies` (not in `dependencies`): upstream VS Code's dev/test
//!   packages (`@anthropic-ai/claude-agent-sdk`, `asar`, `mocha`, `sinon`,
//!   `sinon-test`, ...) are installed in the Land workspace only for test
//!   staging, so a product build must never place them into the tree even when
//!   a compiled module carries a dev-fallback dynamic `import('name')` of one.
//!   A package declared in `dependencies` (or in both) is kept; an undeclared
//!   package (`vsda`) keeps its existing empty-version behaviour and is
//!   filtered by the caller.
//! - Refuses an unreadable or unparsable manifest, or a manifest with no
//!   `dependencies` object, as `Err` (mechanism: `Result`/`ok_or_else`).
//!
//! ## Limits
//!
//! - Includes undeclared packages with an empty value; the set is not an
//!   intersection with the manifest.
//! - Reads `dependencies` and `devDependencies` only; `optionalDependencies`
//!   and `peerDependencies` are not consulted.
//! - Does not check that a package is installed or resolve its subpath.
//! - `landWorkbenchAssets` entries carry the declared range from Rest's
//!   manifest; the upstream manifest's range wins when it also declares the
//!   package.
//!
//! Because: the package set is derived from the tree and the manifest rather
//! than kept as a hand-maintained list.

#[path = "Dependency/Package.rs"]
pub mod Package;

#[path = "Dependency/Sides.rs"]
pub mod Sides;

pub fn Fn(
	Paths:&Layout::RestLayoutRow,

	Out:&str,
) -> anyhow::Result<Vec<Package::Struct::Struct>> {

	let Manifest = Join!(Paths.Dependency, "package.json");

	let Manifest_File = std::fs::File::open(std::path::Path::new(&Manifest))
		.map_err(|Cause| {
			anyhow::anyhow!("Cannot read {Manifest}: {Cause}")
		})?;

	let Parsed:serde_json::Value =
		serde_json::from_reader(std::io::BufReader::new(Manifest_File))?;

	let Declared =
		R!(Parsed |> Key("dependencies") |> Objected).ok_or_else(|| {
			anyhow::anyhow!(
				"no `dependencies` in {}/package.json",

				Paths.Dependency
			)
		})?;

	// Dev/test-only packages are installed in the Land workspace because test
	// staging needs them, but upstream VS Code declares them only under
	// `devDependencies`: they must never be placed into a product tree even
	// when a compiled module carries a dev-fallback dynamic import of one.
	let Dev_Declared = R!(Parsed |> Key("devDependencies") |> Objected);

	let mut Referenced:BBTreeMap<String, Package::Struct::Struct> =
		Default::default();

	for Entry in File::Fn(Out, "js") {
		let Text = Read!(Entry.path());

		// The specifiers come from the AST, not from matching a package name
		// against the file's text: a name that appears in a comment, a string
		// or an unrelated table is not a dependency, and a specifier reaching
		// into a subpath (`@scope/pkg/sub`) still names the package.
		//
		// Every bare package the tree mentions joins the set, whether or not
		// the dependency manifest declares it: `vsda` is loaded by a dynamic
		// import and never declared, yet the served page asks for its wasm. A
		// declared package keeps its declared range in the value; an
		// undeclared one has an empty value and is resolved from the workspace
		// `node_modules` only.
		for Specifier in crate::Reach::Specifiers::Fn(&Text, Entry.path()) {
			let Name =
				R!(Take_Some_Or(Package::Fn::Fn(&Specifier), Each, continue));

			// A Node builtin or a host-provided module (`electron` is replaced
			// by the product's service layer) is not an npm package to place.
			// `node:`-prefixed specifiers name the same builtins.

			if crate::Reach::Explore::Classify::Is_Builtin::Fn(
				Name.strip_prefix("node:").unwrap_or(&Name),
			) || Name == "electron"
			{
				continue;
			}

			if match Dev_Declared {
				Some(Dev) => {
					Dev.contains_key(&Name) && !Declared.contains_key(&Name)
				},

				None => false,
			} {
				continue;
			}

			let Version = match Declared.get(&Name) {
				Some(Each) => {
					R!(Each.as_str() |> Map(|Each| Each.to_string()) |> Default)
				},

				None => String::new(),
			};

			match Referenced.get_mut(&Name) {
				Some(Found) => {
					for Side in Sides(Entry.path()) {
						Found.Sides.insert(Side.to_string());
					}
				},

				None => {
					let mut Set = BBTreeSet::new();

					for Side in Sides(Entry.path()) {
						Set.insert(Side.to_string());
					}

					let _ = Referenced.insert(
						Name.clone(),

						Package::Struct::Struct { Name, Version, Sides:Set },
					);
				},
			}
		}
	}

	// URL-loaded workbench assets are invisible to the AST specifier scan:
	// they are addressed as `node_modules/<name>/...` path strings built at
	// runtime (the language-detection model). Add them as `Webview`-side
	// packages so the root `node_modules` placement carries them.
	for (Name, Version) in Workbench_Assets() {
		match Referenced.get_mut(&Name) {
			Some(Found) => {
				if Found.Version.is_empty() {
					Found.Version = Version;
				}

				Found.Sides.insert(String::from("Webview"));
			},

			None => {
				let mut Sides = BBTreeSet::new();

				Sides.insert(String::from("Webview"));

				let _ = Referenced.insert(
					Name.clone(),

					Package::Struct::Struct { Name, Version, Sides },
				);
			},
		}
	}

	Ok(Referenced.into_iter().map(|(_, Each)| Each).collect())
}

/// Workbench runtime assets declared in Rest's own manifest under
/// `landWorkbenchAssets` as `name -> range`.
///
/// These are packages the compiled workbench loads by URL under
/// `node_modules/<name>/...` (for example
/// `@vscode/vscode-languagedetection/dist/lib/index.js`, its `model/*` files
/// and `vscode-regexp-languagedetection/dist/index.js`), not through a bare
/// import specifier, so the AST scan in `Fn` cannot discover them. Reading the
/// table from Rest's manifest keeps the list declarative and in one place.
pub(crate) fn Workbench_Assets() -> Vec<(String, String)> {

	static CACHED:std::sync::OnceLock<Vec<(String, String)>> =
		std::sync::OnceLock::new();

	CACHED.get_or_init(Read_Workbench_Assets).clone()
}

/// Read `landWorkbenchAssets` from the first readable manifest that declares
/// a non-empty map (the run's working directory, then Rest's crate root).
fn Read_Workbench_Assets() -> Vec<(String, String)> {

	for Candidate in
		["package.json", concat!(env!("CARGO_MANIFEST_DIR"), "/package.json")]
	{
		let Some(Parsed) =
			crate::Modules::Manifest::Read(std::path::Path::new(Candidate))

		else {
			continue;
		};

		let Some(Map) =
			crate::Modules::Manifest::Object(&Parsed, "landWorkbenchAssets")

		else {
			continue;
		};

		let mut Out:Vec<(String, String)> = Map
			.iter()
			.filter_map(|(Name, Range)| {
				Range.as_str().map(|Range| (Name.clone(), Range.to_string()))
			})
			.collect();

		if !Out.is_empty() {
			Out.sort();

			return Out;
		}
	}

	Vec::new()
}

#[cfg(test)]
mod Tests {
	/// A dev-only package referenced by a compiled module's dynamic import is
	/// never returned for placement; real `dependencies` stay.
	#[test]
	fn Dev_Only_Packages_Are_Not_Placed_From_Dynamic_Imports() {
		let Directory = tempfile::tempdir().expect("tempdir");

		let Root = Directory.path();

		let Editor = Root.join("Editor");

		std::fs::create_dir_all(&Editor).expect("editor dir");

		std::fs::write(
			Editor.join("package.json"),

			serde_json::json!({
				"dependencies": {
					"@vscode/diff": "0.0.2-184",
					"jschardet": "3.1.4",
				},
				"devDependencies": {
					"@anthropic-ai/claude-agent-sdk": "0.3.341",
					"asar": "^3.0.3",
					"mocha": "^10.8.2",
				},
			})
			.to_string(),
		)
		.expect("upstream manifest");

		let Out = Root.join("out");

		let Module_Dir = Out.join("vs/platform/agentHost/node/claude");

		std::fs::create_dir_all(&Module_Dir).expect("module dir");

		std::fs::write(
			Module_Dir.join("claudeAgentSdkService.js"),

			"import jschardet from 'jschardet';\n\
			 export async function load() {\n\
			 \tconst diff = await import('@vscode/diff');\n\
			 \tconst sdk = await import('@anthropic-ai/claude-agent-sdk');\n\
			 \tconst asar = await import('asar');\n\
			 \tconst mocha = await import('mocha');\n\
			 \treturn { diff, sdk, asar, mocha, jschardet };\n\
			 }\n",
		)
		.expect("compiled module");

		let Paths = crate::Layout::RestLayoutRow {
			Dependency:{
				let Eliminated:&'static str = Box::leak(
					Editor.to_string_lossy().into_owned().into_boxed_str(),
				);

				Eliminated
			},

			Extension:"extensions",

			Out:"out",

			Source:"src",

			Target:"../Rest/Target/Microsoft/VSCode",
		};

		let Packages =
			super::Fn(&Paths, &Out.to_string_lossy()).expect("dependency scan");

		let Names:Vec<&str> =
			Packages.iter().map(|Each| Each.Name.as_str()).collect();

		assert!(
			Names.contains(&"jschardet"),

			"real upstream dependency stays: {Names:?}"
		);

		assert!(
			Names.contains(&"@vscode/diff"),

			"real upstream dependency stays: {Names:?}"
		);

		for Dev_Only in ["@anthropic-ai/claude-agent-sdk", "asar", "mocha"] {
			assert!(
				!Names.contains(&Dev_Only),

				"dev-only package {Dev_Only} must not be placed: {Names:?}"
			);
		}
	}
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::{
	Layout,
	Server::{Dependency::Sides::Fn as Sides, File},
};
