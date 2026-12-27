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
//!
//! ## Limits
//!
//! - Only the declared `browser` entry bundle is produced. Auxiliary browser
//!   products (language-server workers under `server/dist/browser`, the
//!   markdown worker copy, the TypeScript web worker and its lib files, and
//!   webview bundles) are separate upstream build outputs and stay absent.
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
pub fn Entry(Directory:&Path, Entry:&str) -> Option<PathBuf> {
	let Relative = Entry.trim_start_matches("./").replace('\\', "/");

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
pub fn Target(Directory:&Path, Entry:&str) -> PathBuf {
	let Relative = Entry.trim_start_matches("./").replace('\\', "/");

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
pub async fn Fn(Base:&Path) -> Result<usize> {
	// `Paths.Target` is relative to the Rest run's working directory; Rolldown
	// resolves entries relative to `Cwd`, so a relative `Cwd` joined with a
	// relative entry repeats the prefix and cannot be resolved. Canonicalize
	// the root once and strip the Windows verbatim marker.
	let Base = std::fs::canonicalize(Base)
		.map_err(|Cause| anyhow!("canonicalize {}: {Cause}", Base.display()))?;

	let Base = super::Compile::Plain_Path(&Base);

	let mut Written = 0usize;

	let mut Aliases:Option<Vec<(String, String)>> = None;

	for Each in std::fs::read_dir(&Base)? {
		let Directory = Each?.path();

		if !Directory.is_dir() || !Directory.join("package.json").is_file() {
			continue;
		}

		let Manifest = Directory.join("package.json");

		let Text = std::fs::read_to_string(&Manifest)
			.map_err(|Cause| anyhow!("read {}: {Cause}", Manifest.display()))?;

		let Parsed:Value = match serde_json::from_str(&Text) {
			Ok(Parsed) => Parsed,

			Err(_) => continue,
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
				let Some(Path_Browserify) =
					Find_Entry(&Directory, "path-browserify")
				else {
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

				if let Some(Common) = Find_Entry(
					&Directory,
					"@microsoft/applicationinsights-common",
				) {
					Found.push((
						"@microsoft/applicationinsights-common".to_string(),
						Common.to_string_lossy().into_owned(),
					));
				}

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

	Ok(Written)
}

/// Locate a package's entry script: first through Node-style resolution from
/// the extension, then through the workspace `node_modules` links and pnpm
/// virtual store up from the working directory and extension.
fn Find_Entry(Extension:&Path, Name:&str) -> Option<PathBuf> {
	if let Some(Directory) = crate::Modules::ResolveFrom::Fn(Extension, Name) {
		if let Some(Entry) = Package_Entry(&Directory) {
			return Some(Entry);
		}
	}

	let Encoded = Name.replace('/', "+");

	let mut Starts:Vec<PathBuf> = Vec::new();

	if let Ok(Cwd) = std::env::current_dir() {
		Starts.push(Cwd);
	}

	Starts.push(Extension.to_path_buf());

	for Start in Starts {
		let mut Cursor = Some(Start.as_path());

		while let Some(Directory) = Cursor {
			let Node_Modules = Directory.join("node_modules");

			for Candidate in [
				Node_Modules.join(Name),
				Node_Modules.join(".pnpm").join("node_modules").join(Name),
			] {
				if let Some(Entry) = Package_Entry(&Candidate) {
					return Some(Entry);
				}
			}

			let Store = Node_Modules.join(".pnpm");

			if let Ok(Entries) = std::fs::read_dir(&Store) {
				let mut Names:Vec<String> = Entries
					.flatten()
					.map(|Each| Each.file_name().to_string_lossy().into_owned())
					.filter(|Name| {
						Name == &Encoded
							|| Name.starts_with(&format!("{Encoded}@"))
					})
					.collect();

				Names.sort();

				for Entry_Name in Names {
					let Candidate =
						Store.join(&Entry_Name).join("node_modules").join(Name);

					if let Some(Entry) = Package_Entry(&Candidate) {
						return Some(Entry);
					}
				}
			}

			Cursor = Directory.parent();
		}
	}

	None
}

/// The package's declared `main` script (falling back to `index.js`).
fn Package_Entry(Directory:&Path) -> Option<PathBuf> {
	let Manifest = Directory.join("package.json");

	let Text = std::fs::read_to_string(&Manifest).ok()?;

	let Parsed:Value = serde_json::from_str(&Text).ok()?;

	let Main =
		Parsed.get("main").and_then(|Each| Each.as_str()).unwrap_or("index.js");

	let Candidate = Directory.join(Main);

	if Candidate.is_file() {
		return Some(Candidate);
	}

	let Index = Directory.join("index.js");

	Index.is_file().then_some(Index)
}

/// Bundle one compiled browser module into `Destination` through a temporary
/// sibling, replacing the destination only after Rolldown wrote a full file.
async fn Bundle(
	Directory:&Path,

	Module:&Path,

	Destination:&Path,

	Aliases:&[(String, String)],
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

	let Options = crate::Bundler::Options::Struct {
		Cwd:Some(Directory.to_path_buf()),

		Entries:vec![Module.to_path_buf()],

		OutDir:None,

		OutFile:Some(Temp.clone()),

		Format:Some(rolldown::OutputFormat::Cjs),

		Platform:Some(rolldown::Platform::Browser),

		Target:None,

		Minify:false,

		TreeShaking:false,

		External:EXTERNAL.iter().map(|Each| (*Each).to_string()).collect(),

		ExternalBare:false,

		SourceMap:None,

		Alias:Aliases.to_vec(),

		EntryFileNames:None,

		Define:vec![
			("process.platform".to_string(), "\"web\"".to_string()),
			("process.env".to_string(), "{}".to_string()),
			("process.env.BROWSER_ENV".to_string(), "\"true\"".to_string()),
		],

		ModuleTypes:vec![(".wasm".to_string(), rolldown::ModuleType::Dataurl)],

		Banner:None,

		KeepNames:false,

		CodeSplitting:None,

		PreserveModules:false,

		PreserveModulesRoot:None,
	};

	let Outcome =
		tokio::task::spawn_blocking(move || crate::Bundler::Run::Fn(Options))
			.await
			.map_err(|Cause| {
				anyhow!(
					"browser bundler task failed for {}: {Cause}",
					Destination.display()
				)
			})?;

	if let Err(Cause) = Outcome {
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
		std::fs::copy(&Temp, Destination).map_err(|Copy| {
			anyhow!(
				"write {}: {Copy} (rename failed: {Cause})",
				Destination.display()
			)
		})?;

		let _ = std::fs::remove_file(&Temp);
	}

	Ok(())
}

/// The modules upstream leaves external to every browser extension bundle; the
/// Web Worker extension host supplies them through its require interceptor.
const EXTERNAL:[&str; 2] = ["vscode", "@vscode/internal-github"];

static NEXT:std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

use std::{
	path::{Path, PathBuf},
	sync::atomic::Ordering,
};

use anyhow::{Result, anyhow};
use serde_json::Value;
