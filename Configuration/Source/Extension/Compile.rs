//! # Extension::Compile: compile built-in extension sources
//!
//! ## Contract
//!
//! - `Fn(&Layout::Struct) -> Result<()>`: compiles every built-in extension
//!   whose manifest declares a per-file `out/` `main` or `browser` entry from
//!   its `src/` tree, counting already-built, missing and bundled extensions,
//!   then emits each per-file `out/` module tree as CommonJS, matching upstream
//!   VS Code's extension compilation.
//! - Refuses a read or compile failure with an error (mechanism:
//!   `anyhow::Result`/`?`).
//! - Repairs a stale ESM `out/` tree left by an earlier build by converting
//!   every module in that tree to CommonJS, so an incremental build does not
//!   keep shipping `__dirname`/`require` failures.
//!
//! ## Limits
//!
//! - An entry outside `out/` (a `dist/` bundle) is counted, not guessed at.
//! - An entry that already exists is counted without recompiling its
//!   TypeScript; its module tree is still converted if it is stale ESM.

/// Compile every built-in extension whose manifest declares a per-file `out/`
/// entry point, from its own `src/` tree.
///
/// A built-in extension declares a node `main` and/or a web `browser` entry,
/// either under `out/` (`./out/main`, `./out/extension`) or under a nested
/// client tree (`./client/out/node/htmlClientMain`). Both fields are read:
/// the node host runs `main` and the web workbench runs `browser`. The source
/// root is the directory before `out/` with `src` in place of `out`: `out/`
/// reads `src/`, `client/out/` reads `client/src/`. Each root compiles with the
/// same compiler the editor tree uses; an entry outside `out/` (a `dist/`
/// bundle) is counted, not guessed at. An entry that already exists is counted
/// without recompiling. Every per-file `out/` tree is then emitted as
/// CommonJS through Rolldown's preserved-module mode, matching upstream
/// VS Code's CommonJS extension output and keeping Node's `__dirname`,
/// `require`, and extensionless package resolution intact.
///
/// # Errors
///
/// Returns an error when the extension root cannot be read or the compiler
/// fails on an extension source tree.
pub async fn Fn(Paths:&Layout::Struct) -> Result<()> {
	let Base = std::path::Path::new(Paths.Target).join(Paths.Extension);

	let mut Built = 0usize;

	let mut Ready = 0usize;

	let mut Bundled = 0usize;

	let mut Missing = 0usize;

	for Each in std::fs::read_dir(&Base)? {
		let Directory = Each?.path();

		if !Directory.is_dir() {
			continue;
		}

		let Manifest = Directory.join("package.json");

		if !Manifest.is_file() {
			continue;
		}

		let Parsed:Value = R!(Take_Ok_Or(
			serde_json::from_str(&Read!(&Manifest)),
			Each,
			_,
			continue
		));

		let DirectoryName = Directory
			.file_name()
			.and_then(|Name| Name.to_str())
			.unwrap_or("?")
			.to_string();

		// The node host runs `main`; the web workbench runs `browser`. Both
		// may be per-file `out/` entries or `dist/` bundles.
		let mut Entries:Vec<String> = Vec::new();

		for Field in ["main", "browser"] {
			if let Some(Text) = Parsed.get(Field).and_then(|Each| Each.as_str())
			{
				let Text = Text.trim().to_string();

				if !Text.is_empty() && !Entries.contains(&Text) {
					Entries.push(Text);
				}
			}
		}

		for Entry in Entries {
			let Relative = Entry.trim_start_matches("./").to_string();

			if Relative.is_empty() {
				continue;
			}

			// Already built (incremental run): the entry or its `.js` is
			// there.
			if Directory.join(&Relative).exists()
				|| Directory.join(format!("{}.js", Relative)).exists()
			{
				Ready += 1;

				continue;
			}

			// `out/...` reads `src/`; `client/out/...` reads `client/src/`.
			let Some((Source, Output)) = Roots::Fn(&Directory, &Relative)
			else {
				Bundled += 1;

				continue;
			};

			if !Source.is_dir() {
				Missing += 1;

				println!(
					"extensions	warn: {} declares main/browser {} but has \
					 no {}",
					DirectoryName,
					Relative,
					Source.display()
				);

				continue;
			}

			crate::Compiler::Lifecycle::Run::Fn::Fn(
				crate::Configuration::Request::Compile::Struct::Fn(
					vec![vec![R!(Source |> Lossy)]],
					vec![
						"node_modules".to_string(),
						".d.ts".to_string(),
						"/test/".to_string(),
					],
					R!(Output |> Lossy),
				),
				false,
			)
			.await?;

			Built += 1;
		}
	}

	let (Trees, Modules) = CommonJsAll(&Base).await?;

	println!("extensions	commonjs trees={} modules={}", Trees, Modules);

	println!(
		"extensions	{} compiled from src, {} already present, {} missing \
		 source, {} left to a bundler",
		Built, Ready, Missing, Bundled
	);

	Ok(())
}

/// Convert every per-file extension `out/` tree that still carries ESM
/// syntax to CommonJS, returning the number of converted trees and modules.
async fn CommonJsAll(Base:&Path) -> Result<(usize, usize)> {
	let mut Trees = 0usize;

	let mut Modules = 0usize;

	for Entry in std::fs::read_dir(Base)?.flatten() {
		let Directory = Entry.path();

		if !Directory.is_dir() || !Directory.join("package.json").is_file() {
			continue;
		}

		for Out in [Directory.join("out"), Directory.join("client").join("out")]
		{
			let (Count, Converted) = CommonJsTree(&Out).await?;

			if Converted {
				Trees += 1;

				Modules += Count;
			}
		}
	}

	Ok((Trees, Modules))
}

async fn CommonJsTree(Out:&Path) -> Result<(usize, bool)> {
	if !Out.is_dir() {
		return Ok((0, false));
	}

	// `Out` is relative to the Rest run's working directory (`Paths.Target` is
	// `../Rest/Target/...`). Rolldown resolves every entry relative to `Cwd`,
	// so pass it an absolute tree; a relative `Cwd` joined with the relative
	// entries repeats the prefix and cannot be resolved.
	let Absolute = std::fs::canonicalize(Out).map_err(|Cause| {
		anyhow::anyhow!("canonicalize {}: {Cause}", Out.display())
	})?;

	// `canonicalize` yields a verbatim (`\\?\`) path on Windows; rolldown's
	// resolver expects an ordinary absolute path.
	let Absolute = Absolute
		.strip_prefix(r"\\?\")
		.map_or(Absolute.clone(), Path::to_path_buf);

	let Out = Absolute.as_path();

	let mut Files = Vec::new();

	CollectJs(Out, &mut Files)?;

	Files.sort();

	let mut Stale = false;

	for File in &Files {
		let Text = std::fs::read_to_string(File).map_err(|Cause| {
			anyhow::anyhow!("read {}: {Cause}", File.display())
		})?;

		if HasEsmSyntax(&Text) {
			Stale = true;

			break;
		}
	}

	if !Stale {
		return Ok((Files.len(), false));
	}

	let Temp = std::env::temp_dir().join(format!(
		"land-ext-cjs-{}-{}",
		std::process::id(),
		NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
	));

	let _ = std::fs::remove_dir_all(&Temp);

	std::fs::create_dir_all(&Temp)?;

	let Options = crate::Bundler::Options::Struct {
		Cwd:Some(Out.to_path_buf()),

		Entries:Files.clone(),

		OutDir:Some(Temp.clone()),

		OutFile:None,

		Format:Some(rolldown::OutputFormat::Cjs),

		Platform:Some(rolldown::Platform::Node),

		Minify:false,

		TreeShaking:false,

		External:Vec::new(),

		ExternalBare:true,

		SourceMap:None,

		Alias:Vec::new(),

		EntryFileNames:None,

		Define:Vec::new(),

		Banner:None,

		KeepNames:false,

		CodeSplitting:None,

		PreserveModules:true,

		PreserveModulesRoot:Some(Out.to_string_lossy().into_owned()),
	};

	// Rolldown spawns module-loader work onto the Tokio runtime. Run its
	// blocking `futures::executor::block_on` on the blocking pool so the
	// runtime stays free to drive those tasks instead of deadlocking or
	// dropping them when no runtime is active.
	let Outcome =
		tokio::task::spawn_blocking(move || crate::Bundler::Run::Fn(Options))
			.await
			.map_err(|Cause| {
				anyhow::anyhow!("CommonJS bundler task failed: {Cause}")
			})?;

	if let Err(Cause) = Outcome {
		let _ = std::fs::remove_dir_all(&Temp);

		return Err(anyhow::anyhow!(
			"convert {} to CommonJS: {Cause}",
			Out.display()
		));
	}

	let Copied = CopyJs(&Temp, &Temp, Out)?;

	let _ = std::fs::remove_dir_all(&Temp);

	if Copied == 0 {
		return Err(anyhow::anyhow!(
			"CommonJS conversion of {} emitted no modules",
			Out.display()
		));
	}

	for File in &Files {
		let Text = std::fs::read_to_string(File).map_err(|Cause| {
			anyhow::anyhow!("read {}: {Cause}", File.display())
		})?;

		if HasEsmSyntax(&Text) {
			return Err(anyhow::anyhow!(
				"CommonJS conversion left ESM syntax in {}",
				File.display()
			));
		}
	}

	Ok((Copied, true))
}

fn CollectJs(
	Directory:&Path,

	Files:&mut Vec<std::path::PathBuf>,
) -> Result<()> {
	for Entry in std::fs::read_dir(Directory).map_err(|Cause| {
		anyhow::anyhow!("read {}: {Cause}", Directory.display())
	})? {
		let Path = Entry?.path();

		if Path.is_dir() {
			if Path.file_name().and_then(|Each| Each.to_str())
				== Some("node_modules")
			{
				continue;
			}

			CollectJs(&Path, Files)?;
		} else if Path.extension().and_then(|Each| Each.to_str()) == Some("js")
		{
			Files.push(Path);
		}
	}

	Ok(())
}

fn CopyJs(Root:&Path, Directory:&Path, Destination:&Path) -> Result<usize> {
	let mut Count = 0usize;

	for Entry in std::fs::read_dir(Directory).map_err(|Cause| {
		anyhow::anyhow!("read {}: {Cause}", Directory.display())
	})? {
		let Path = Entry?.path();

		if Path.is_dir() {
			Count += CopyJs(Root, &Path, Destination)?;
		} else if Path.extension().and_then(|Each| Each.to_str()) == Some("js")
		{
			let Relative = Path.strip_prefix(Root).map_err(|Cause| {
				anyhow::anyhow!("relative path {}: {Cause}", Path.display())
			})?;

			let Target = Destination.join(Relative);

			if let Some(Parent) = Target.parent() {
				std::fs::create_dir_all(Parent)?;
			}

			std::fs::copy(&Path, &Target).map_err(|Cause| {
				anyhow::anyhow!(
					"copy {} to {}: {Cause}",
					Path.display(),
					Target.display()
				)
			})?;

			Count += 1;
		}
	}

	Ok(Count)
}

fn HasEsmSyntax(Text:&str) -> bool {
	for Line in Text.lines() {
		let Line = Line.trim_start_matches('\u{feff}').trim_start();

		if Line.starts_with("import ")
			|| Line.starts_with("import{")
			|| Line.starts_with("import*")
			|| Line.starts_with("import.meta")
			|| Line.starts_with("export ")
			|| Line.starts_with("export{")
			|| Line.starts_with("export*")
		{
			return true;
		}
	}

	false
}

static NEXT:std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

use std::path::Path;

use anyhow::Result;
use serde_json::Value;

use crate::Layout;
use super::Manifest::Roots;
