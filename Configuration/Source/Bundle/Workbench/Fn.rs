//! # Bundle::Workbench::Fn: the Rolldown workbench bundle producer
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
//!   `vs/sessions/electron-browser/sessions.js` (mechanism: `Entries`).
//! - `MUST` rewrite `await import(workbenchUrl)` to a literal relative import
//!   for the Electron and Sessions boots so Rolldown follows the workbench main
//!   (mechanism: `Entry::Prepare_Entry`).
//! - `MUST` emit `runtime.vscodeFileRoot` as the normalised request `baseURL`
//!   (the bundle mount under `/RestBundle/<variant>/`) (mechanism: `Runtime`).
//! - `MUST` mirror the compiled tree's runtime assets (CSS, worker entries,
//!   wasm, NLS scripts/data and `product.json`) into the bundle without
//!   overwriting an emitted chunk, declare them additively in `assets` and
//!   `files`, and leave the `nls`, `product` and `workerBase` runtime URLs
//!   naming the compiled tree (mechanism: `Assets::Copy` and
//!   `Entry::Collect_Files`).
//! - `MUST` treat the mirrored worker entries as additive copies only: Rest's
//!   `Rewrite::Resource::Worker` rewrites the `FileAccess.asBrowserUri` worker
//!   and extension-host iframe descriptors to origin-based
//!   `/Static/Application/` URLs before bundling, so a bundled workbench loads
//!   the complete compiled module closure rather than a raw copy whose static
//!   imports are absent from the bundle.
//! - `MUST` validate the static asset graph of the declared files and write it
//!   as the undeclared sidecar `asset-graph.json` beside `manifest.json`
//!   (mechanism: `AssetGraph::Collect::From_Files`, `Validate` and `Write`).
//! - Refuses an unknown schema, variant, mode, logical entry, non-empty
//!   externals, a missing compiled tree or entry, and a missing entry chunk as
//!   `Err`.
//!
//! ## Limits
//!
//! - It bundles the entry's Rolldown graph and mirrors selected runtime assets
//!   beside it. Stylesheets resolve through `FileAccess` against
//!   `vscodeFileRoot` (the bundle mount) and are served from the copy; the
//!   explicit `nls`, `product` and `workerBase` URLs keep naming the compiled
//!   tree at `/Static/Application/`, so their copies are additive mirrors.
//!   Built-in extensions stay in the sibling `extensions/` tree, already served
//!   from `/Static/extensions/`.
//! - The transformed Electron and Sessions entries are temporary siblings of
//!   the compiled entry and are removed after the bundle attempt.
//! - `asset-graph.json` is not declared in `files`: it is a build-time
//!   validation artifact for external checks and is not copied by consumers
//!   that copy declared rows only.

/// Semantic producer version recorded in the bundle manifest; bump when the
/// bundle producer's output contract changes (never on a package-version bump,
/// so a package bump does not change cached bundle output bytes).
const PRODUCER_VERSION:&str = "land.rest.bundle.v1";

/// Bundle the workbench for one request into `Out`.
///
/// # Errors
///
/// Returns an error when the request is invalid, the compiled tree or entry is
/// missing, Rolldown fails, or the bundle cannot be published atomically.
pub fn Fn(Request:Request, Out:&Path) -> Result<Manifest> {
	if Request.Schema != Request_Schema::Const {
		bail!(
			"request schema `{}` is not `{}`",
			Request.Schema,
			Request_Schema::Const
		);
	}

	let Variant = Request.Variant.trim().to_ascii_lowercase();

	let Entry_Relative = match Variant.as_str() {
		"electron" => Common::Bundle::Workbench::Entries::Electron::Const,

		"browser" | "workbench" => Common::Bundle::Workbench::Entries::Browser::Const,

		"sessions" => Common::Bundle::Workbench::Entries::Sessions::Const,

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

	let BuildID = Request.BuildID.trim().to_string();

	if BuildID.is_empty() {
		bail!("request.buildID is empty");
	}

	if !Request.Externals.is_empty() {
		bail!("a bundled workbench must not declare externals");
	}

	let Base = Input::Normalise_Base::Fn(&Request.BaseURL, &Variant)?;

	let Tree = Input::Find_Tree::Fn()?;

	let Entry_Path = Tree.join(Entry_Relative);

	if !Entry_Path.is_file() {
		bail!("compiled workbench entry is missing: {}", Entry_Path.display());
	}

	let Source_Digest = match Request.SourceDigest.trim() {
		"" => Input::Tree_Digest::Fn(&Tree)?,

		Other => Other.to_string(),
	};

	let Cache_Key = match Request.CacheKey.trim() {
		"" => Input::Cache_Key_Of::Fn(&Request, &Source_Digest),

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
		Publish::Remove_Path::Fn(&Staging).map_err(|Each| {
			anyhow!("staging clear {}: {Each}", Staging.display())
		})?;
	}

	std::fs::create_dir_all(&Staging).map_err(|Each| {
		anyhow!("staging create {}: {Each}", Staging.display())
	})?;

	let (Bundle_Entry, Temp_Entry) =
		match Entry::Prepare_Entry::Fn(&Entry_Path, &Variant) {
			Ok(Value) => Value,

			Err(Cause) => {
				let _ = Publish::Remove_Path::Fn(&Staging);

				return Err(Cause);
			},
		};

	let Outcome = (|| -> Result<Manifest> {
		let Define:Vec<(String, String)> = Request
			.Defines
			.iter()
			.map(|(Key, Value)| (Key.clone(), Input::Define_Value::Fn(Value)))
			.collect();

		crate::Bundler::Run::Fn(crate::Bundler::Options::Struct {
			CWD:Some(Tree.clone()),

			Entries:vec![Bundle_Entry.clone()],

			EntryNames:Vec::new(),

			OutDir:Some(Staging.clone()),

			OutFile:None,

			Format:Some(OutputFormat::Esm),

			Platform:Some(Platform::Browser),

			Target:None,

			Minify:Request.Minify.unwrap_or(false),

			TreeShaking:true,

			External:Vec::new(),

			ExternalBare:false,

			SourceMap:None,

			Alias:Vec::new(),

			EntryFileNames:Some(Common::Bundle::Workbench::Entries::File::Const.to_string()),

			Define,

			ModuleTypes:Vec::new(),

			Banner:None,

			KeepNames:false,

			CodeSplitting:None,

			PreserveModules:false,

			PreserveModulesRoot:None,
		})
		.map_err(|Each| anyhow!("rolldown: {Each}"))?;

		if !Staging.join(Common::Bundle::Workbench::Entries::File::Const).is_file() {
			bail!(
				"rolldown did not write the entry chunk {}",
				Staging.join(Common::Bundle::Workbench::Entries::File::Const).display()
			);
		}

		// Runtime assets the compiled tree already holds are mirrored into the
		// bundle: stylesheets resolve against `vscodeFileRoot` (this mount) and
		// the rest are additive copies declared in the manifest. The bundler's
		// emitted chunks always win; existing runtime URLs are unchanged.
		let Copied_Assets = Assets::Copy::Fn(&Tree, &Staging)?;

		let Files = Entry::Collect_Files::Fn(&Staging, Common::Bundle::Workbench::Entries::File::Const)?;

		// Static asset graph of the bundle: MIME type, embedded route and the
		// already-computed SHA-256 of every declared file plus the canonical
		// metadata digest. Validated before publish and written as an
		// undeclared sidecar beside the manifest, so consumers that copy only
		// the declared rows (`files`) are unaffected.
		let Graph = Common::Bundle::AssetGraph::Collect::From_Files(&Files);

		Common::Bundle::AssetGraph::Validate::Fn(
			&Graph,
			&[Common::Bundle::Workbench::Entries::File::Const],
		)?;

		Common::Bundle::AssetGraph::Write::Fn(
			&Staging.join("asset-graph.json"),
			&Graph,
		)?;

		let Bundle_Manifest = Manifest {
			Schema:Manifest_Schema::Const.to_string(),

			BuildID:BuildID.clone(),

			Producer:Producer {
				Name:String::from("Rest"),

				Version:PRODUCER_VERSION.to_string(),
			},

			Profile:Request.Profile.clone(),

			Route:Request.Route.clone(),

			Variant:Variant.clone(),

			Mode:Mode.to_string(),

			Base:Base.clone(),

			Entry:Common::Bundle::Workbench::Entries::File::Const.to_string(),

			Shims:Request.Shims.clone(),

			Overlays:Request.Overlays.clone(),

			Files,

			Runtime:Runtime {
				VSCodeFileRoot:Base.clone(),

				WorkerBase:String::from("/Worker.js"),

				NLS:String::from("/Static/Application/vs/nls.js"),

				Product:String::from("/Static/Application/product.json"),
			},

			Inputs:Inputs {
				SourceDigest:Source_Digest.clone(),

				CacheKey:Cache_Key.clone(),

				Entry:Logical_Entry.to_string(),
			},

			Assets:Copied_Assets,
		};

		Manifest::Write(&Staging.join("manifest.json"), &Bundle_Manifest)?;

		Publish::Publish::Fn(&Staging, &Out)?;

		Ok(Bundle_Manifest)
	})();

	if let Some(Temp) = Temp_Entry {
		let _ = std::fs::remove_file(Temp);
	}

	if Outcome.is_err() {
		let _ = Publish::Remove_Path::Fn(&Staging);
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

#[cfg(test)]
mod Tests {
	#[test]
	fn Producer_Version_Is_Semantic_Not_Package_Version() {
		assert_eq!(super::PRODUCER_VERSION, "land.rest.bundle.v1");

		assert_ne!(super::PRODUCER_VERSION, env!("CARGO_PKG_VERSION"));
	}
}

use std::path::{Path, PathBuf};

use anyhow::{Result, anyhow, bail};
use rolldown::{OutputFormat, Platform};

use Common::Bundle::Manifest::Model::File::Struct as File;

use super::{
	super::Manifest::{
		Constants::{Manifest_Schema, Request_Schema},
		Model::{
			Inputs::Struct as Inputs,
			Manifest::Struct as Manifest,
			Producer::Struct as Producer,
			Request::Struct as Request,
			Runtime::Struct as Runtime,
		},
	},
	Assets,
	Entry,
	Input,
	Publish,
};
