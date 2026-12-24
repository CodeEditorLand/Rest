//! # Extension::Compile: compile built-in extension sources
//!
//! ## Contract
//!
//! - `Fn(&Layout::Struct) -> Result<()>`: compiles every built-in extension
//!   whose manifest declares a per-file `out/` `main` or `browser` entry from
//!   its `src/` tree, counting already-built, missing and bundled extensions.
//! - Refuses a read or compile failure with an error (mechanism:
//!   `anyhow::Result`/`?`).
//!
//! ## Limits
//!
//! - An entry outside `out/` (a `dist/` bundle) is counted, not guessed at.
//! - An entry that already exists is counted without recompiling.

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
/// without recompiling.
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

	println!(
		"extensions	{} compiled from src, {} already present, {} missing \
		 source, {} left to a bundler",
		Built, Ready, Missing, Bundled
	);

	Ok(())
}

use anyhow::Result;
use serde_json::Value;

use crate::Layout;

use super::Manifest::Roots;
