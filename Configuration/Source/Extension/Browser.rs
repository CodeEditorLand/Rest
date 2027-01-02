//! # Extension::Browser: bundle the declared browser entries of built-ins
//!
//! ## Contract
//!
//! - `Entry(&Path, &str) -> Option<PathBuf>`: maps a declared
//!   `dist/browser/...` browser entry (`client/dist/browser/...` included) to
//!   the per-file module the extension compiler emitted under the matching
//!   `out/` tree. It prefers `out/browser/<name>.js`, then
//!   `out/<name>.browser.js`, then `out/<name>.js`, so both browser-only
//!   entries and shared `extension.ts` entries resolve without running
//!   upstream's per-extension esbuild scripts.
//! - `Fn(&Path) -> Result<usize>`: for every built-in extension whose
//!   `package.json` declares such a browser entry and whose compiled module
//!   exists, bundles that module and its runtime dependencies into the declared
//!   `dist/browser/` target with Rolldown (`Platform::Browser`, CommonJS,
//!   `vscode` and `@vscode/internal-github` external, `path` aliased to the
//!   installed `path-browserify`, `@microsoft/applicationinsights-common`
//!   aliased to its pnpm-store copy when present, `.wasm` loaded as a data URL
//!   and upstream's browser `process.*` defines) and returns how many bundles
//!   were written.
//! - Refuses a Rolldown failure, a missing output file or a missing
//!   `path-browserify` as an error instead of leaving a declared entry absent.
//! - Declared entry overrides: when an upstream esbuild script emits a bundle
//!   whose name differs from the compiled source module, `ENTRY_SOURCES` maps
//!   the manifest's `dist/browser/...` path (with or without the `.js` suffix
//!   the manifest may omit) to that compiled module before the
//!   `out/browser/<name>.js` / `out/<name>.browser.js` / `out/<name>.js`
//!   heuristics run (`vscode-test-resolver`: `dist/browser/testResolverMain.js`
//!   <- `out/extension.browser.js`).
//!
//! ## Limits
//!
//! - Besides the declared `browser` entry bundle, the browser language-server
//!   workers (`server/dist/browser/{json,css,html}ServerMain.js`) and the
//!   markdown language-server worker copy (`dist/browser/serverWorkerMain.js`)
//!   are produced from the compiled `out/` tree. `TypeScript` adds the
//!   TypeScript web tsserver worker (`dist/browser/typescript/tsserver.web.js`,
//!   bundled from `web/src/webServer.ts` with Rolldown/OXC) and the TypeScript
//!   lib files, `typesMap.json` and locale packs beside it. Other upstream
//!   auxiliary browser products (webview/preview/notebook bundles) are produced
//!   by `Extension::Webview`, which runs beside this stage.
//! - Bundles are rebuilt on every compile run; the per-file `out/` trees stay
//!   the cached stage.
//! - The bundle starts from the compiled CommonJS `out/` module rather than
//!   from TypeScript source, so it relies on `Extension::Compile` having
//!   produced that tree and its Rolldown runtime helper.
//! - `@vscode/extension-telemetry@0.9.9` imports
//!   `@microsoft/applicationinsights-common` without declaring it as a
//!   dependency, and extension package placement does not yet put it in
//!   `extensions/node_modules`; the bundler aliases it from the workspace pnpm
//!   store so the two affected bundles stay self-contained.
//!
//! Because: upstream builds each extension's web entry with its own
//! `esbuild.browser.mts`; Rest already compiles the same sources per file and
//! ships Rolldown, so bundling the compiled browser module closes the
//! `dist/browser/` gap without invoking any upstream npm script.

/// Map a declared `dist/browser/...` browser entry to its compiled per-file
/// module under `out/` (or `<prefix>/out/`), or `None` when the entry is not a
/// bundle target or no compiled module exists for it.
pub fn Entry(Directory: &Path, Entry: &str) -> Option<PathBuf> {
	let Relative = Spatial::Path::Module::Fn(Entry);

	let Name =
		Directory.file_name().and_then(|Each| Each.to_str()).unwrap_or("");

	// Upstream manifests spell browser entries either with or without the
	// `.js` suffix (`./dist/browser/testResolverMain` vs
	// `./dist/browser/extension.js`); compare both sides without it.
	let Declared = format!("{Relative}");

	let Declared = Declared.strip_suffix(".js").unwrap_or(&Declared);

	for (Extension, Entry, Source) in ENTRY_SOURCES {
		if *Extension == Name
			&& Entry.strip_suffix(".js").unwrap_or(*Entry) == Declared
		{
			let Candidate = Directory.join(*Source);

			return Candidate.is_file().then_some(Candidate);
		}
	}

	let (Prefix, Tail) = match Relative.strip_prefix("dist/browser/") {
		Some(Tail) => ("", Tail),

		None => {
			let (Prefix, Tail) = Relative.split_once("/dist/browser/")?;

			(Prefix, Tail)
		},
	};

	let Tail = Tail.strip_suffix(".js").unwrap_or(Tail);

	if Tail.is_empty()
		|| Tail.split('/').any(|Each| Each.is_empty() || Each == "..")
	{
		return None;
	}

	let Out = match Prefix.is_empty() {
		true => Directory.join("out"),

		false => Directory.join(Prefix).join("out"),
	};

	let mut Candidates = Vec::new();

	if !Tail.contains('/') {
		Candidates.push(Out.join("browser").join(format!("{Tail}.js")));
	}

	Candidates.push(Out.join(format!("{Tail}.browser.js")));

	Candidates.push(Out.join(format!("{Tail}.js")));

	Candidates.into_iter().find(|Each| Each.is_file())
}

/// The file a declared browser entry names: `<entry>.js` when the manifest
/// omits the suffix, otherwise the declared path.
pub fn Target(Directory: &Path, Entry: &str) -> PathBuf {
	let Relative = Spatial::Path::Module::Fn(Entry);

	let Relative = match Relative.ends_with(".js") {
		true => Relative,

		false => format!("{Relative}.js"),
	};

	Directory.join(Relative)
}

/// Bundle every declared `dist/browser/...` browser entry whose compiled
/// per-file module exists under `Base`. Returns the number of bundles written.
///
/// # Errors
///
/// Returns an error when an extension manifest cannot be read, when no
/// `path-browserify` is installed, or when Rolldown fails or writes no output.
pub async fn Fn(Base: &Path) -> Result<usize> {
	// `Paths.Target` is relative to the Rest run's working directory; Rolldown
	// resolves entries relative to `CWD`, so a relative `CWD` joined with a
	// relative entry repeats the prefix and cannot be resolved. Canonicalize
	// the root once and strip the Windows verbatim marker.
	let Base = Hosted::File::Reads::Canonical::Resolve(Base)
		.map_err(|Cause| anyhow!("canonicalize {}: {Cause}", Base.display()))?;

	let mut Written = 0usize;

	let mut Aliases: Option<Vec<(String, String)>> = None;

	for Each in std::fs::read_dir(&Base)? {
		let Directory = Each?.path();

		if !Directory.is_dir() || !Directory.join("package.json").is_file() {
			continue;
		}

		let Manifest = Directory.join("package.json");

		let Scanned =
			Hosted::Scan::File::Parsed::<Result<serde_json::Value, String>>(
				"extension-browser-manifest-json",
				&Manifest,
				|Text| {
					serde_json::from_str::<serde_json::Value>(Text)
						.map_err(|Cause| Cause.to_string())
				},
			)
			.map_err(|Cause| anyhow!("read {}: {Cause}", Manifest.display()))?;

		let Ok(Parsed) = Scanned.as_ref() else {
			continue;
		};

		let Some(Entry_Text) =
			Parsed.get("browser").and_then(|Each| Each.as_str())
		else {
			continue;
		};

		let Entry_Text = Entry_Text.trim();

		if Entry_Text.is_empty() {
			continue;
		}

		let Some(Module) = Entry(&Directory, Entry_Text) else {
			continue;
		};

		let Found = match Aliases.clone() {
			Some(Found) => Found,

			None => {
				let Found = Find_Aliases(&Directory)?;

				Aliases = Some(Found.clone());

				Found
			},
		};

		let Destination = Target(&Directory, Entry_Text);

		let Name =
			Directory.file_name().and_then(|Each| Each.to_str()).unwrap_or("?");

		Bundle(&Directory, &Module, &Destination, &Found).await?;

		Written += 1;

		println!(
			"extensions\tbrowser bundle {Name}: {} -> {}",
			Module.strip_prefix(&Directory).unwrap_or(&Module).display(),
			Destination
				.strip_prefix(&Directory)
				.unwrap_or(&Destination)
				.display()
		);
	}

	// Upstream's per-extension `esbuild.browser.mts` scripts also emit browser
	// language-server workers beside the declared extension entry; bundle those
	// from the compiled `out/` tree as well so the browser clients find them at
	// the paths they request.
	Written += Workers(&Base, &Aliases).await?;

	Ok(Written)
}

/// The browser-extension bundler aliases: `path` to the installed
/// `path-browserify`, and every runtime-only package pnpm's
/// `packageExtensions` declares (the telemetry package's undeclared
/// `@microsoft/applicationinsights-common` edge among them) when it is
/// present. The runtime table is the single source shared with placement.
fn Find_Aliases(Directory: &Path) -> Result<Vec<(String, String)>> {
	let Some(Path_Browserify) = Find_Entry(Directory, "path-browserify") else {
		return Err(anyhow!(
			"bundle {} browser entry: path-browserify is not \
			 installed in the workspace node_modules or pnpm \
			 store",
			Directory.display()
		));
	};

	let mut Found = vec![(
		"path".to_string(),
		Path_Browserify.to_string_lossy().into_owned(),
	)];

	for (Name, _) in crate::Extension::Packages::Runtime_Dependencies() {
		if Name == "path-browserify" {
			continue;
		}

		if let Some(Entry) = Find_Entry(Directory, &Name) {
			Found.push((Name, Entry.to_string_lossy().into_owned()));
		}
	}

	Ok(Found)
}

/// Locate a package's entry script: first through Node-style resolution from
/// the extension, then through the shared installed-package catalogue over
/// the workspace `node_modules` roots and their pnpm virtual stores (the
/// working directory and the extension ancestors).
fn Find_Entry(Extension: &Path, Name: &str) -> Option<PathBuf> {
	if let Some(Directory) = crate::Modules::ResolveFrom::Fn(Extension, Name) {
		if let Some(Entry) = Package_Entry(&Directory) {
			return Some(Entry);
		}
	}

	let mut Roots = crate::Modules::Roots::Fn();

	for Root in crate::Modules::Roots::From(Extension) {
		if !Roots.contains(&Root) {
			Roots.push(Root);
		}
	}

	let mut Catalog = crate::Modules::Installed::Catalog::New(Roots.clone());

	for Candidate in Catalog.Of(Name) {
		if let Some(Entry) = Package_Entry(&Candidate.Directory) {
			return Some(Entry);
		}
	}

	for Root in Roots {
		if let Some(Entry) =
			Package_Entry(&Root.join(".pnpm").join("node_modules").join(Name))
		{
			return Some(Entry);
		}
	}

	None
}

/// The package's declared `main` script (falling back to `index.js`).
fn Package_Entry(Directory: &Path) -> Option<PathBuf> {
	let Parsed = crate::Modules::Manifest::Read_At(Directory)?;

	let Candidate = Directory.join(
		crate::Modules::Manifest::Text(&Parsed, "main")
			.unwrap_or_else(|| String::from("index.js")),
	);

	if Candidate.is_file() {
		return Some(Candidate);
	}

	let Index = Directory.join("index.js");

	Index.is_file().then_some(Index)
}

/// Bundle one compiled browser module into `Destination` through a temporary
/// sibling, replacing the destination only after Rolldown wrote a full file.
async fn Bundle(
	Directory: &Path,

	Module: &Path,

	Destination: &Path,

	Aliases: &[(String, String)],
) -> Result<()> {
	Bundle_With(
		Directory,
		Module,
		Destination,
		Some(rolldown::OutputFormat::Cjs),
		Aliases,
		&[],
		false,
		&[],
	)
	.await
}

/// Bundle one compiled browser module into `Destination` with an explicit
/// output format, extra aliases, tree-shaking switch and extra externals
/// (beyond the shared `vscode`/`@vscode/internal-github` pair).
pub(super) async fn Bundle_With(
	Directory: &Path,

	Module: &Path,

	Destination: &Path,

	Format: Option<rolldown::OutputFormat>,

	Aliases: &[(String, String)],

	Extra_Aliases: &[(String, String)],

	TreeShaking: bool,

	Extra_External: &[&str],
) -> Result<()> {
	let Some(Parent) = Destination.parent() else {
		return Err(anyhow!(
			"browser entry {} has no parent directory",
			Destination.display()
		));
	};

	std::fs::create_dir_all(Parent)
		.map_err(|Cause| anyhow!("create {}: {Cause}", Parent.display()))?;

	let Stem = Destination
		.file_stem()
		.and_then(|Each| Each.to_str())
		.unwrap_or("bundle");

	let Temp = Parent.join(format!(
		".{Stem}.tmp-{}-{}.js",
		std::process::id(),
		NEXT.fetch_add(1, Ordering::Relaxed)
	));

	let _ = std::fs::remove_file(&Temp);

	let Options = crate::Bundler::Options::BundlerOptionsRow {
		CWD: Some(Directory.to_path_buf()),

		Entries: vec![Module.to_path_buf()],

		EntryNames: Vec::new(),

		OutDir: None,

		OutFile: Some(Temp.clone()),

		Format,

		Platform: Some(rolldown::Platform::Browser),

		Target: None,

		Minify: false,

		TreeShaking,

		External: {
			let mut Combined: Vec<String> =
				EXTERNAL.iter().map(|Each| (*Each).to_string()).collect();

			Combined
				.extend(Extra_External.iter().map(|Each| (*Each).to_string()));

			Combined
		},

		ExternalBare: false,

		SourceMap: None,

		Alias: {
			let mut Combined = Aliases.to_vec();

			Combined.extend(Extra_Aliases.iter().cloned());

			Combined
		},

		EntryFileNames: None,

		Define: vec![
			("process.platform".to_string(), "\"web\"".to_string()),
			("process.env".to_string(), "{}".to_string()),
			("process.env.BROWSER_ENV".to_string(), "\"true\"".to_string()),
		],

		ModuleTypes: vec![(".wasm".to_string(), rolldown::ModuleType::Dataurl)],

		Banner: None,

		KeepNames: false,

		CodeSplitting: None,

		PreserveModules: false,

		PreserveModulesRoot: None,
	};

	let Bundle_Task = Hosted::Execution::Spawn::Blocking(
		Hosted::Execution::Lane::ExecutionLane::Background,
		move || crate::Bundler::Run::Fn(Options),
	)
	.await;

	if let Err(Cause) = Bundle_Task.await.map_err(|Cause| {
		anyhow!(
			"browser bundler task failed for {}: {Cause}",
			Destination.display()
		)
	})? {
		let _ = std::fs::remove_file(&Temp);

		return Err(anyhow!(
			"bundle browser entry {}: {Cause}",
			Destination.display()
		));
	}

	if !Temp.is_file() {
		let _ = std::fs::remove_file(&Temp);

		return Err(anyhow!(
			"bundle browser entry {}: Rolldown wrote no output",
			Destination.display()
		));
	}

	if Destination.exists() {
		std::fs::remove_file(Destination).map_err(|Cause| {
			anyhow!("replace {}: {Cause}", Destination.display())
		})?;
	}

	if let Err(Cause) = std::fs::rename(&Temp, Destination) {
		match Hosted::File::Writes::CopyChanged::Fn(&Temp, Destination) {
			Ok(_) => {},

			Err(Hosted::File::Writes::CopyChanged::Fault::Read { Why, .. })
			| Err(Hosted::File::Writes::CopyChanged::Fault::Not_Utf8 { Why, .. })
			| Err(Hosted::File::Writes::CopyChanged::Fault::Write { Why, .. }) => {
				return Err(anyhow!(
					"write {}: {Why} (rename failed: {Cause})",
					Destination.display()
				));
			},
		}

		let _ = std::fs::remove_file(&Temp);
	}

	Ok(())
}

/// Copy `Source` to `Destination` only when the bytes differ (or the
/// destination is absent), streaming both files in bounded chunks through
/// `Hosted::File::Writes::CopyChanged` and creating the destination's parent first.
pub(super) fn Copy_If_Changed(
	Source: &Path,

	Destination: &Path,
) -> Result<bool> {
	match Hosted::File::Writes::CopyChanged::Fn(Source, Destination) {
		Ok(Changed) => Ok(Changed),

		Err(Hosted::File::Writes::CopyChanged::Fault::Read { Why, .. }) => {
			Err(anyhow!("read {}: {Why}", Source.display()))
		},

		Err(Hosted::File::Writes::CopyChanged::Fault::Not_Utf8 { Why, .. }) => {
			Err(anyhow!("read {}: {Why}", Source.display()))
		},

		Err(Hosted::File::Writes::CopyChanged::Fault::Write { Why, .. }) => {
			Err(anyhow!("write {}: {Why}", Destination.display()))
		},
	}
}

/// Bundle the auxiliary browser worker products upstream's per-extension
/// `esbuild.browser.mts` scripts emit besides the declared extension entry:
/// the json/css/html language-server workers under `server/dist/browser/` and
/// the markdown language-server worker copy under `dist/browser/`.
async fn Workers(
	Base: &Path,

	Cached: &Option<Vec<(String, String)>>,
) -> Result<usize> {
	let mut Written = 0usize;

	let mut Found: Option<Vec<(String, String)>> = None;

	// Language servers whose browser build bundles a worker from the compiled
	// per-file `server/out/browser/<name>ServerWorkerMain.js` entry into the
	// `server/dist/browser/<name>ServerMain.js` file the browser client loads.
	for (Name, Entry, Output) in [
		(
			"json-language-features",
			"server/out/browser/jsonServerWorkerMain.js",
			"server/dist/browser/jsonServerMain.js",
		),
		(
			"css-language-features",
			"server/out/browser/cssServerWorkerMain.js",
			"server/dist/browser/cssServerMain.js",
		),
		(
			"html-language-features",
			"server/out/browser/htmlServerWorkerMain.js",
			"server/dist/browser/htmlServerMain.js",
		),
	] {
		let Directory = Base.join(Name);

		let Module = Directory.join(Entry);

		if !Module.is_file() {
			continue;
		}

		let Aliases = match Found.clone() {
			Some(Each) => Each,

			None => {
				let Each = match Cached {
					Some(Each) => Each.clone(),

					None => Find_Aliases(Base)?,
				};

				Found = Some(Each.clone());

				Each
			},
		};

		let Destination = Directory.join(Output);

		let mut Extra: Vec<(String, String)> = Vec::new();

		let mut Generated: Option<PathBuf> = None;

		// Upstream's html browser build replaces `javascriptLibs.ts` with a
		// generated module that carries the TypeScript libs and jQuery typings
		// inline; the per-file compile of the same source reads them from disk
		// with `fs`/`path`, which a browser worker cannot do. Point the worker
		// bundle's `./javascriptLibs.js` import at an equivalent generated
		// module.
		if Name == "html-language-features" {
			if let Some(Text) = Inlined_Javascript_Libs(Base, &Directory)? {
				let Parent = Directory.join("server/dist/browser");

				let Temp = Parent.join(format!(
					".land-javascriptLibs.tmp-{}-{}.js",
					std::process::id(),
					NEXT.fetch_add(1, Ordering::Relaxed)
				));

				Hosted::File::Writes::WriteChanged::Fn(&Temp, &Text).map_err(
					|Cause| anyhow!("write {}: {Cause}", Temp.display()),
				)?;

				let Target = Temp.to_string_lossy().into_owned();

				Extra.push(("./javascriptLibs.js".to_string(), Target.clone()));

				Extra.push(("./modes/javascriptLibs.js".to_string(), Target));

				Generated = Some(Temp);
			}
		}

		let Bundled = Bundle_With(
			&Directory,
			&Module,
			&Destination,
			Some(rolldown::OutputFormat::Esm),
			&Aliases,
			&Extra,
			false,
			&[],
		)
		.await;

		if let Some(Temp) = Generated {
			let _ = std::fs::remove_file(Temp);
		}

		Bundled?;

		Written += 1;

		println!("extensions\tbrowser worker {Name}: {Entry} -> {Output}");
	}

	// Upstream's markdown browser build copies the prebuilt language-server
	// worker from `vscode-markdown-languageserver/dist/browser/workerMain.js`
	// into the extension's `dist/browser/serverWorkerMain.js`.
	let Markdown = Base.join("markdown-language-features");

	let Worker = Base.join(
		"node_modules/vscode-markdown-languageserver/dist/browser/workerMain.js",
	);

	if Markdown.is_dir() && Worker.is_file() {
		let Destination = Markdown.join("dist/browser/serverWorkerMain.js");

		Copy_If_Changed(&Worker, &Destination)?;

		Written += 1;

		println!(
			"extensions\tbrowser worker markdown-language-features: \
			 vscode-markdown-languageserver/dist/browser/workerMain.js -> \
			 dist/browser/serverWorkerMain.js"
		);
	}

	// Upstream's TypeScript browser build also emits the web tsserver worker
	// (`web/src/webServer.ts` -> `dist/browser/typescript/tsserver.web.js`)
	// and copies the TypeScript lib `.d.ts` files, `typesMap.json` and the
	// diagnostic-message language packs beside it. The client constructs the
	// worker as a classic script, so it is bundled from TypeScript source as
	// an IIFE with OXC's build-time transform.
	Written += TypeScript::Fn(Base).await?;

	Ok(Written)
}

/// Generate the browser-safe `javascriptLibs` module for the html language
/// server: the TypeScript libs reachable from `es2020.full` plus jQuery's
/// typings, keyed by the names the server asks `loadLibrary` for.
fn Inlined_Javascript_Libs(
	Base: &Path,

	Directory: &Path,
) -> Result<Option<String>> {
	let Libs = Base.join("node_modules/typescript/lib");

	let JQuery = Directory.join("server/lib/jquery.d.ts");

	if !Libs.is_dir() || !JQuery.is_file() {
		return Ok(None);
	}

	let mut Queue: Vec<String> = vec!["es2020.full".to_string()];

	let mut Seen: BBTreeSet<String> = BBTreeSet::new();

	let mut Files: Vec<(String, String)> = Vec::new();

	while let Some(Name) = Queue.pop() {
		let FileName = match Name.is_empty() {
			true => "lib.d.ts".to_string(),

			false => format!("lib.{Name}.d.ts"),
		};

		if !Seen.insert(FileName.clone()) {
			continue;
		}

		let Ok(Content) = Hosted::Scan::File::Text(&Libs.join(&FileName))
		else {
			continue;
		};

		for Line in Content.lines() {
			if let Some(Rest) = Line.split("/// <reference lib=\"").nth(1) {
				if let Some(Reference) = Rest.split('"').next() {
					Queue.push(Reference.to_string());
				}
			}
		}

		Files.push((FileName, Content.to_string()));
	}

	Files.push((
		"jquery".to_string(),
		Hosted::Scan::File::Text(&JQuery)
			.map(|Text| Text.to_string())
			.map_err(|Cause| anyhow!("read {}: {Cause}", JQuery.display()))?,
	));

	let mut Code = Hosted::Text::Builder::TextBuilderRow::New();

	Code.Line("const libs = {};");

	for (Name, Content) in &Files {
		let Key = Syntactic::TypeScript::Emit::String::Fn(Name);

		let Value = Syntactic::TypeScript::Emit::String::Fn(Content);

		Code.Text("libs[").Text(&Key).Text("] = ").Text(&Value).Line(";");
	}

	Code.Line("export function loadLibrary(name) { return libs[name] || ''; }");

	Ok(Some(Code.Finish()))
}

/// The modules upstream leaves external to every browser extension bundle; the
/// Web Worker extension host supplies them through its require interceptor.
const EXTERNAL: [&str; 2] = ["vscode", "@vscode/internal-github"];

/// Manifest `dist/browser/...` entries whose upstream esbuild script emits a
/// bundle name that does not match the compiled source module's file name.
pub(crate) const ENTRY_SOURCES: &[(&str, &str, &str)] = &[(
	"vscode-test-resolver",
	"dist/browser/testResolverMain.js",
	"out/extension.browser.js",
)];

mod TypeScript;

static NEXT: std::sync::atomic::AtomicU64 =
	std::sync::atomic::AtomicU64::new(0);

use std::{
	path::{Path, PathBuf},
	sync::atomic::Ordering,
};

use bbtree::unsync::BBTreeSet;
use anyhow::{Result, anyhow};

#[cfg(test)]
mod Tests {
	/// The declared override maps the test resolver's browser entry to its
	/// compiled source module, while the heuristic still answers for an
	/// ordinary declared browser entry.
	#[test]
	fn Entry_Uses_Declared_Override_And_Heuristic() {
		let Root = std::env::temp_dir().join(format!(
			"land-browser-entry-{}-{}",
			std::process::id(),
			std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				.map(|Each| Each.as_nanos())
				.unwrap_or(0)
		));

		let Resolver = Root.join("vscode-test-resolver");

		std::fs::create_dir_all(Resolver.join("out")).expect("create out");

		let Compiled = Resolver.join("out/extension.browser.js");

		std::fs::write(&Compiled, "exports.activate = () => {};")
			.expect("write compiled browser module");

		assert_eq!(
			super::Entry(&Resolver, "./dist/browser/testResolverMain.js"),
			Some(Compiled.clone())
		);

		// The upstream manifest spells the entry without the `.js` suffix.
		assert_eq!(
			super::Entry(&Resolver, "./dist/browser/testResolverMain"),
			Some(Compiled.clone())
		);

		assert_eq!(
			super::Entry(&Resolver, "./dist/browser/otherMain.js"),
			None
		);

		let Ordinary = Root.join("ordinary");

		std::fs::create_dir_all(Ordinary.join("out/browser"))
			.expect("create ordinary out");

		let Browser = Ordinary.join("out/browser/extension.js");

		std::fs::write(&Browser, "exports.activate = () => {};")
			.expect("write ordinary browser module");

		assert_eq!(
			super::Entry(&Ordinary, "./dist/browser/extension.js"),
			Some(Browser)
		);

		let _ = std::fs::remove_dir_all(&Root);
	}
}
