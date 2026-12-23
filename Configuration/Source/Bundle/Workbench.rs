//! # Bundle::Workbench: the Rolldown workbench bundle producer
//!
//! ## Contract
//!
//! - `Fn(Request, Out) -> Result<Manifest>`: validates a
//!   `land.rest.bundle.request.v1`, resolves the compiled tree, selects the
//!   variant's working boot entry, optionally rewrites the computed workbench
//!   import of the Electron and Sessions boots, bundles with Rolldown as ESM
//!   for the browser, writes the bundle into a sibling staging directory, and
//!   atomically publishes it as `<Out>` with `manifest.json` last.
//! - `MUST` map `electron` to
//!   `vs/code/electron-browser/workbench/workbench.js`, `browser` and
//!   `workbench` to `vs/code/browser/workbench/workbench.js`, and `sessions` to
//!   `vs/sessions/electron-browser/sessions.js` (mechanism: `Entry_Of`).
//! - `MUST` rewrite `await import(workbenchUrl)` to a literal relative import
//!   for the Electron and Sessions boots so Rolldown follows the workbench main
//!   (mechanism: `Prepare_Entry`).
//! - `MUST` emit `runtime.vscodeFileRoot` as the normalised request `baseUrl`
//!   (the bundle mount under `/RestBundle/<variant>/`) and copy nothing from
//!   the compiled tree; the manifest only declares files the bundle produced
//!   (mechanism: `Runtime` and `Collect_Files`).
//! - Refuses an unknown schema, variant, mode, logical entry, non-empty
//!   externals, a missing compiled tree or entry, and a missing entry chunk as
//!   `Err`.
//!
//! ## Limits
//!
//! - It bundles only the entry's Rolldown graph; runtime assets that are
//!   resolved by `FileAccess` or `importAMDNodeModule` (CSS, workers, wasm,
//!   NLS, product, extensions) remain in the compiled tree at
//!   `/Static/Application/` and are not copied into the bundle. The explicit
//!   `nls`, `product` and `workerBase` URLs keep naming that tree while
//!   `vscodeFileRoot` names the bundle mount.
//! - The transformed Electron and Sessions entries are temporary siblings of
//!   the compiled entry and are removed after the bundle attempt.

use std::path::{Path, PathBuf};

use anyhow::{Result, anyhow, bail};
use rolldown::{OutputFormat, Platform};

use super::Manifest::{
	File,
	Hash_Bytes,
	Inputs,
	Manifest,
	Manifest_Schema,
	Producer,
	Request,
	Request_Schema,
	Runtime,
};

/// The working boot entry for the Electron variant.
const Entry_Electron:&str = "vs/code/electron-browser/workbench/workbench.js";

/// The working boot entry for the browser and base workbench variants.
const Entry_Browser:&str = "vs/code/browser/workbench/workbench.js";

/// The working boot entry for the Sessions variant.
const Entry_Sessions:&str = "vs/sessions/electron-browser/sessions.js";

/// The emitted entry file name.
const Entry_File:&str = "workbench.entry.js";

/// Bundle the workbench for one request into `Out`.
///
/// # Errors
///
/// Returns an error when the request is invalid, the compiled tree or entry is
/// missing, Rolldown fails, or the bundle cannot be published atomically.
pub fn Fn(Request:Request, Out:&Path) -> Result<Manifest> {
	if Request.Schema != Request_Schema {
		bail!("request schema `{}` is not `{Request_Schema}`", Request.Schema);
	}

	let Variant = Request.Variant.trim().to_ascii_lowercase();

	let Entry_Relative = match Variant.as_str() {
		"electron" => Entry_Electron,

		"browser" | "workbench" => Entry_Browser,

		"sessions" => Entry_Sessions,

		Other => {
			bail!(
				"unknown bundle variant `{Other}` (expected electron, browser, \
				 workbench or sessions)"
			);
		},
	};

	let Mode = match Request.Mode.trim() {
		"" => "bundled",

		Other => Other,
	};

	if Mode != "bundled" {
		bail!("bundle mode `{Mode}` is not supported; only `bundled` is");
	}

	let Logical_Entry = match Request.Entry.trim() {
		"" => "workbench",

		Other => Other,
	};

	if Logical_Entry != "workbench" {
		bail!(
			"logical entry `{Logical_Entry}` is not a bundled workbench entry"
		);
	}

	let BuildId = Request.BuildId.trim().to_string();

	if BuildId.is_empty() {
		bail!("request.buildId is empty");
	}

	if !Request.Externals.is_empty() {
		bail!("a bundled workbench must not declare externals");
	}

	let Base = Normalise_Base(&Request.BaseUrl, &Variant)?;

	let Tree = Find_Tree()?;

	let Entry_Path = Tree.join(Entry_Relative);

	if !Entry_Path.is_file() {
		bail!("compiled workbench entry is missing: {}", Entry_Path.display());
	}

	let Source_Digest = match Request.SourceDigest.trim() {
		"" => Tree_Digest(&Tree)?,

		Other => Other.to_string(),
	};

	let Cache_Key = match Request.CacheKey.trim() {
		"" => Cache_Key_Of(&Request, &Source_Digest),

		Other => Other.to_string(),
	};

	let Out = std::path::absolute(Out)
		.map_err(|Each| anyhow!("bundle output {}: {Each}", Out.display()))?;

	let Parent = Out
		.parent()
		.map(Path::to_path_buf)
		.unwrap_or_else(|| PathBuf::from("."));

	std::fs::create_dir_all(&Parent).map_err(|Each| {
		anyhow!("bundle parent {}: {Each}", Parent.display())
	})?;

	let Name = Out
		.file_name()
		.and_then(|Each| Each.to_str())
		.unwrap_or("bundle")
		.to_string();

	let Staging =
		Parent.join(format!(".{Name}.staging-{}", std::process::id()));

	if Staging.exists() {
		Remove_Path(&Staging).map_err(|Each| {
			anyhow!("staging clear {}: {Each}", Staging.display())
		})?;
	}

	std::fs::create_dir_all(&Staging).map_err(|Each| {
		anyhow!("staging create {}: {Each}", Staging.display())
	})?;

	let (Bundle_Entry, Temp_Entry) = match Prepare_Entry(&Entry_Path, &Variant)
	{
		Ok(Value) => Value,

		Err(Cause) => {
			let _ = Remove_Path(&Staging);

			return Err(Cause);
		},
	};

	let Outcome = (|| -> Result<Manifest> {
		let Define:Vec<(String, String)> = Request
			.Defines
			.iter()
			.map(|(Key, Value)| (Key.clone(), Define_Value(Value)))
			.collect();

		crate::Bundler::Run(crate::Bundler::Options {
			Cwd:Some(Tree.clone()),

			Entries:vec![Bundle_Entry.clone()],

			OutDir:Some(Staging.clone()),

			OutFile:None,

			Format:Some(OutputFormat::Esm),

			Platform:Some(Platform::Browser),

			Minify:Request.Minify.unwrap_or(false),

			TreeShaking:true,

			External:Vec::new(),

			SourceMap:None,

			Alias:Vec::new(),

			EntryFileNames:Some(Entry_File.to_string()),

			Define,

			Banner:None,

			KeepNames:false,

			CodeSplitting:None,
		})
		.map_err(|Each| anyhow!("rolldown: {Each}"))?;

		if !Staging.join(Entry_File).is_file() {
			bail!(
				"rolldown did not write the entry chunk {}",
				Staging.join(Entry_File).display()
			);
		}

		let Files = Collect_Files(&Staging, Entry_File)?;

		let Bundle_Manifest = Manifest {
			Schema:Manifest_Schema.to_string(),

			BuildId:BuildId.clone(),

			Producer:Producer {
				Name:String::from("Rest"),

				Version:env!("CARGO_PKG_VERSION").to_string(),
			},

			Profile:Request.Profile.clone(),

			Route:Request.Route.clone(),

			Variant:Variant.clone(),

			Mode:Mode.to_string(),

			Base:Base.clone(),

			Entry:Entry_File.to_string(),

			Shims:Request.Shims.clone(),

			Overlays:Request.Overlays.clone(),

			Files,

			Runtime:Runtime {
				VscodeFileRoot:Base.clone(),

				WorkerBase:String::from("/Worker.js"),

				Nls:String::from("/Static/Application/vs/nls.js"),

				Product:String::from("/Static/Application/product.json"),
			},

			Inputs:Inputs {
				SourceDigest:Source_Digest.clone(),

				CacheKey:Cache_Key.clone(),

				Entry:Logical_Entry.to_string(),
			},
		};

		Manifest::Write(&Staging.join("manifest.json"), &Bundle_Manifest)?;

		Publish(&Staging, &Out)?;

		Ok(Bundle_Manifest)
	})();

	if let Some(Temp) = Temp_Entry {
		let _ = std::fs::remove_file(Temp);
	}

	if Outcome.is_err() {
		let _ = Remove_Path(&Staging);
	}

	let Published = Outcome?;

	println!(
		"workbench-bundle\t{} {}\t{}\t{} file(s)\tentry {}",
		Published.Variant,
		Published.Mode,
		Out.display(),
		Published.Files.len(),
		Published.Entry
	);

	Ok(Published)
}

/// The public base URL, defaulting to `/RestBundle/<variant>/`.
fn Normalise_Base(Base:&str, Variant:&str) -> Result<String> {
	let mut Value = match Base.trim() {
		"" => format!("/RestBundle/{Variant}/"),

		Other => Other.to_string(),
	};

	if !Value.starts_with('/') {
		bail!("baseUrl must start with `/`: {Value}");
	}

	if !Value.ends_with('/') {
		Value.push('/');
	}

	Ok(Value)
}

/// Resolve the compiled tree from the working directory's known layouts.
fn Find_Tree() -> Result<PathBuf> {
	let Cwd = std::env::current_dir()
		.map_err(|Each| anyhow!("working directory: {Each}"))?;

	let Candidates = [
		"../Rest/Target/Microsoft/VSCode/out",
		"Target/Microsoft/VSCode/out",
		"Element/Rest/Target/Microsoft/VSCode/out",
	];

	for Candidate in Candidates {
		let Path = Cwd.join(Candidate);

		if Path.is_dir() {
			return Ok(Path);
		}
	}

	bail!(
		"compiled workbench tree not found; tried {}",
		Candidates
			.iter()
			.map(|Each| Cwd.join(Each).display().to_string())
			.collect::<Vec<_>>()
			.join(", ")
	);
}

/// Prepare the entry Rolldown reads; Electron and Sessions need a literal
/// import of their workbench main.
fn Prepare_Entry(
	Entry_Path:&Path,

	Variant:&str,
) -> Result<(PathBuf, Option<PathBuf>)> {
	let Target = match Variant {
		"electron" => Some("../../../workbench/workbench.desktop.main.js"),

		"sessions" => Some("../sessions.desktop.main.js"),

		_ => None,
	};

	let Some(Target) = Target else {
		return Ok((Entry_Path.to_path_buf(), None));
	};

	let Text = std::fs::read_to_string(Entry_Path).map_err(|Each| {
		anyhow!("entry read {}: {Each}", Entry_Path.display())
	})?;

	let Rewritten = Rewrite_Import(&Text, Target)
		.map_err(|Each| anyhow!("{}: {Each}", Entry_Path.display()))?;

	let Temp = Entry_Path.with_file_name(format!(
		".workbench.entry.{}.tmp.js",
		std::process::id()
	));

	if let Err(Cause) = std::fs::write(&Temp, Rewritten) {
		let _ = std::fs::remove_file(&Temp);

		return Err(anyhow!("entry temp write {}: {Cause}", Temp.display()));
	}

	Ok((Temp.clone(), Some(Temp)))
}

/// Replace the computed workbench import with a literal relative import.
fn Rewrite_Import(Text:&str, Target:&str) -> Result<String> {
	let Literal = format!("await import(\"{Target}\")");

	let Next = Text.replace("await import(workbenchUrl)", &Literal);

	if Next != Text {
		return Ok(Next);
	}

	let Next =
		Text.replace("import(workbenchUrl)", &format!("import(\"{Target}\")"));

	if Next != Text {
		return Ok(Next);
	}

	bail!("computed workbench import `workbenchUrl` was not found");
}

/// One define value as Rolldown replacement text.
fn Define_Value(Value:&serde_json::Value) -> String {
	match Value {
		serde_json::Value::String(Each) => Each.clone(),

		_ => Value.to_string(),
	}
}

/// A deterministic digest of the compiled tree's files.
fn Tree_Digest(Root:&Path) -> Result<String> {
	use sha2::Digest as _;

	let mut Hasher = sha2::Sha256::new();

	for Each in walkdir::WalkDir::new(Root).sort_by_file_name() {
		let Entry = Each.map_err(|Cause| {
			anyhow!("tree walk {}: {Cause}", Root.display())
		})?;

		if !Entry.file_type().is_file() {
			continue;
		}

		let Path = Entry.path();

		let Relative = Path.strip_prefix(Root).map_err(|Cause| {
			anyhow!("tree relative {}: {Cause}", Path.display())
		})?;

		let Relative = Relative.to_string_lossy().replace('\\', "/");

		let Bytes = std::fs::read(Path).map_err(|Cause| {
			anyhow!("tree read {}: {Cause}", Path.display())
		})?;

		Hasher.update(Relative.as_bytes());

		Hasher.update([0u8]);

		Hasher.update(Bytes.as_slice());

		Hasher.update([0u8]);
	}

	let Digest = Hasher.finalize();

	Ok(hex::encode(&Digest))
}

/// The cache key of one request over its source digest and bundle options.
fn Cache_Key_Of(Request:&Request, Source_Digest:&str) -> String {
	let Defines = Request
		.Defines
		.iter()
		.map(|(Key, Value)| format!("{Key}={}", Value))
		.collect::<Vec<_>>()
		.join(",");

	let Text = [
		Source_Digest.to_string(),
		Request.BuildId.clone(),
		Request.Profile.clone(),
		Request.Route.clone(),
		Request.Variant.clone(),
		Request.Mode.clone(),
		Request.Entry.clone(),
		Request.BaseUrl.clone(),
		Request.Minify.unwrap_or(false).to_string(),
		Request.Shims.join(","),
		Request.Overlays.join(","),
		Defines,
	]
	.join("\u{1f}");

	Hash_Bytes(Text.as_bytes())
}

/// Every file in the staging directory, sorted by path.
fn Collect_Files(Root:&Path, Entry:&str) -> Result<Vec<File>> {
	let mut Files:Vec<File> = Vec::new();

	for Each in walkdir::WalkDir::new(Root).sort_by_file_name() {
		let Item = Each.map_err(|Cause| {
			anyhow!("bundle walk {}: {Cause}", Root.display())
		})?;

		if !Item.file_type().is_file() {
			continue;
		}

		let Path = Item.path();

		let Relative = Path.strip_prefix(Root).map_err(|Cause| {
			anyhow!("bundle relative {}: {Cause}", Path.display())
		})?;

		let Relative = Relative.to_string_lossy().replace('\\', "/");

		if Relative == "manifest.json" {
			continue;
		}

		let Bytes = std::fs::read(Path).map_err(|Cause| {
			anyhow!("bundle read {}: {Cause}", Path.display())
		})?;

		Files.push(File {
			Path:Relative.clone(),

			Kind:Kind_Of(&Relative, Entry).to_string(),

			Bytes:Bytes.len() as u64,

			Sha256:Hash_Bytes(&Bytes),
		});
	}

	Files.sort_by(|A, B| A.Path.cmp(&B.Path));

	Ok(Files)
}

/// The manifest kind of one bundle-relative file.
fn Kind_Of(Relative:&str, Entry:&str) -> &'static str {
	if Relative == Entry {
		return "entry";
	}

	let Lower = Relative.to_ascii_lowercase();

	if Lower.ends_with(".map") {
		"sourcemap"
	} else if Lower.ends_with(".css") {
		"css"
	} else if Lower.ends_with(".wasm") {
		"wasm"
	} else if Lower.ends_with(".js")
		|| Lower.ends_with(".mjs")
		|| Lower.ends_with(".cjs")
	{
		"chunk"
	} else if Lower.ends_with("product.json") {
		"product"
	} else {
		"asset"
	}
}

/// Publish the staging directory as `Out`, replacing an existing tree only
/// after the new one is complete.
fn Publish(Staging:&Path, Out:&Path) -> Result<()> {
	let Parent = Out
		.parent()
		.map(Path::to_path_buf)
		.unwrap_or_else(|| PathBuf::from("."));

	let Name =
		Out.file_name().and_then(|Each| Each.to_str()).unwrap_or("bundle");

	let Previous =
		Parent.join(format!(".{Name}.previous-{}", std::process::id()));

	if Out.exists() {
		if Previous.exists() {
			Remove_Path(&Previous).map_err(|Each| {
				anyhow!("previous clear {}: {Each}", Previous.display())
			})?;
		}

		std::fs::rename(Out, &Previous)
			.map_err(|Each| anyhow!("move {} aside: {Each}", Out.display()))?;

		match std::fs::rename(Staging, Out) {
			Ok(()) => {
				if let Err(Cause) = Remove_Path(&Previous) {
					eprintln!(
						"warn: previous bundle {} not removed: {Cause}",
						Previous.display()
					);
				}
			},

			Err(Cause) => {
				let _ = std::fs::rename(&Previous, Out);

				return Err(anyhow!("publish {}: {Cause}", Out.display()));
			},
		}
	} else {
		std::fs::rename(Staging, Out)
			.map_err(|Each| anyhow!("publish {}: {Each}", Out.display()))?;
	}

	Ok(())
}

/// Remove one path whether it is a file or a directory.
fn Remove_Path(Path:&Path) -> std::io::Result<()> {
	if Path.is_dir() {
		std::fs::remove_dir_all(Path)
	} else if Path.exists() {
		std::fs::remove_file(Path)
	} else {
		Ok(())
	}
}
