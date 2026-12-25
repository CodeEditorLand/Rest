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

	let (Scanned, Rewritten, Edits) = FixAll(&Base)?;

	println!(
		"extensions	specifiers scanned={} rewritten={} edits={}",
		Scanned, Rewritten, Edits
	);

	println!(
		"extensions	{} compiled from src, {} already present, {} missing \
		 source, {} left to a bundler",
		Built, Ready, Missing, Bundled
	);

	Ok(())
}

/// Rewrites extensionless relative ESM specifiers in every built-in
/// extension's emitted `out/` tree to the file the compiler actually emitted.
/// Node's ESM resolver requires explicit extensions, while the per-file
/// TypeScript emit preserves the extensionless specifiers written for TS
/// module resolution. Idempotent: an explicit specifier is left untouched.
fn FixAll(Base:&Path) -> Result<(usize, usize, usize)> {
	let mut Scanned = 0usize;

	let mut Rewritten = 0usize;

	let mut Edits = 0usize;

	let Ok(Entries) = std::fs::read_dir(Base) else {
		return Ok((0, 0, 0));
	};

	for Entry in Entries.flatten() {
		let Directory = Entry.path();

		if !Directory.is_dir() || !Directory.join("package.json").is_file() {
			continue;
		}

		for Out in [Directory.join("out"), Directory.join("client").join("out")]
		{
			let (S, R, E) = FixTree(&Out)?;

			Scanned += S;

			Rewritten += R;

			Edits += E;
		}
	}

	Ok((Scanned, Rewritten, Edits))
}

fn FixTree(Directory:&Path) -> Result<(usize, usize, usize)> {
	if !Directory.is_dir() {
		return Ok((0, 0, 0));
	}

	let mut Scanned = 0usize;

	let mut Rewritten = 0usize;

	let mut Edits = 0usize;

	let Entries = std::fs::read_dir(Directory).map_err(|Cause| {
		anyhow::anyhow!("read {}: {Cause}", Directory.display())
	})?;

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		if Path.is_dir() {
			if Path.file_name().and_then(|Each| Each.to_str())
				== Some("node_modules")
			{
				continue;
			}

			let (S, R, E) = FixTree(&Path)?;

			Scanned += S;

			Rewritten += R;

			Edits += E;

			continue;
		}

		if Path.extension().and_then(|Each| Each.to_str()) != Some("js") {
			continue;
		}

		Scanned += 1;

		let Text = std::fs::read_to_string(&Path).map_err(|Cause| {
			anyhow::anyhow!("read {}: {Cause}", Path.display())
		})?;

		let (New, Count) = FixText(&Text, &Path)?;

		if Count > 0 {
			std::fs::write(&Path, New).map_err(|Cause| {
				anyhow::anyhow!("write {}: {Cause}", Path.display())
			})?;

			Rewritten += 1;

			Edits += Count;
		}
	}

	Ok((Scanned, Rewritten, Edits))
}

fn FixText(Text:&str, File:&Path) -> Result<(String, usize)> {
	let Static = Regex::new(
		r#"(?m)(\b(?:from|import)\s*)(["'])(\.{1,2}/[^"'\r\n]+)(["'])"#,
	)?;

	let Dynamic =
		Regex::new(r#"(\bimport\s*\(\s*)(["'])(\.{1,2}/[^"'\r\n]+)(["'])"#)?;

	let Directory = File.parent().unwrap_or_else(|| Path::new("."));

	let Count = Cell::new(0usize);

	let Rewrite = |Caps:&regex::Captures<'_>| -> String {
		if Caps[2] != Caps[4] {
			return Caps[0].to_string();
		}

		let Specifier = &Caps[3];

		match Resolve(Specifier, Directory) {
			Some(Next) if Next != Specifier => {
				Count.set(Count.get() + 1);

				format!("{}{}{}{}", &Caps[1], &Caps[2], Next, &Caps[4])
			},

			_ => Caps[0].to_string(),
		}
	};

	let First = Static.replace_all(Text, &Rewrite).into_owned();

	let Second = Dynamic.replace_all(&First, &Rewrite).into_owned();

	Ok((Second, Count.get()))
}

/// The explicit specifier naming an emitted file, or `None` when the
/// specifier already names an exact file or no candidate exists.
fn Resolve(Specifier:&str, Directory:&Path) -> Option<String> {
	let Relative = Specifier.starts_with("./")
		|| Specifier.starts_with("../")
		|| Specifier == "."
		|| Specifier == "..";

	if !Relative || Specifier.contains('?') || Specifier.contains('#') {
		return None;
	}

	if Directory.join(Specifier).is_file() {
		return None;
	}

	for Suffix in [".ts", ".tsx", ".mts", ".cts"] {
		if let Some(Stem) = Specifier.strip_suffix(Suffix) {
			let Candidate = format!("{Stem}.js");

			if Directory.join(&Candidate).is_file() {
				return Some(Candidate);
			}
		}
	}

	let WithJs = format!("{Specifier}.js");

	if Directory.join(&WithJs).is_file() {
		return Some(WithJs);
	}

	let WithIndex = format!("{Specifier}/index.js");

	if Directory.join(&WithIndex).is_file() {
		return Some(WithIndex);
	}

	None
}

use std::{cell::Cell, path::Path};

use regex::Regex;
use anyhow::Result;
use serde_json::Value;

use crate::Layout;
use super::Manifest::Roots;
