//! # Extension: derive the extension manifest from the trees
//!
//! ## Contract
//!
//! - `Fn(&Layout::Struct) -> Result<()>`: scans the built-in extension root and
//!   the user roots (`~/.land`, `~/.fiddee`, `~/.vscode`), resolves
//!   `package.nls.json` placeholders, keeps the first extension for each id,
//!   and writes `<Target>/extensions.manifest.json` with the extensions sorted
//!   by id and paths slash-normalised, with a printed count.
//! - `Roots(&Path, <Entry>) -> Option<(PathBuf, PathBuf)>`: maps an `out/...`
//!   or `<Prefix>/out/...` entry to its `src/` and `out/` roots; any other
//!   entry (such as a `dist/` bundle) answers `None`.
//! - `Compile(&Layout::Struct) -> Result<()>`: compiles every built-in
//!   extension whose manifest declares a per-file `out/` `main` or `browser`
//!   entry from its `src/` tree, counting already-built, missing and bundled
//!   extensions.
//! - `MUST` keep the first root's id: a later root cannot displace an id
//!   already seen (mechanism: `HashSet::insert`).
//! - Refuses read, JSON or compile failures with an error (mechanism:
//!   `anyhow::Result`/`?`); an unreadable extension root contributes no
//!   extensions.
//!
//! ## Limits
//!
//! - Built-in extensions whose directory is in
//!   `Artifact::Server::Candidate::Excluded()` are skipped in the manifest.
//! - A built-in extension's recorded path is `<Extension>/<dir>` relative to
//!   the app root, not the staging path.
//! - An extension directory without a readable or parseable `package.json`, or
//!   without an `id`/`name`, is skipped by `Scan` without a diagnostic.
//!
//! Because: the manifest is derived from the roots the build actually produced,
//! in one process, rather than from a consumer-supplied path read one file at a
//! time.

use std::{
	collections::HashSet,
	path::{Path, PathBuf},
};

use anyhow::Result;
use rayon::prelude::*;
use serde_json::{Map, Value, json};

use crate::Layout;

/// The built-in extension rows derived from the pinned manifests.
pub mod Catalog;

/// Placement of the runtime packages the built-ins import.
pub mod Packages;

/// One extension as the manifest records it.
struct Found {
	/// The extension id (`<publisher>.<name>`).
	ID:String,

	/// The extension directory path.
	Path:String,

	/// The parsed `package.json` with NLS placeholders resolved.
	Manifest:Value,

	/// True when the extension came from the built-in tree (the placed
	/// product tree) rather than a user root.
	Builtin:bool,
}

/// Derive and write the extension manifest for the tree this build produced.
///
/// # Errors
///
/// Returns an error when the manifest cannot be serialised or written.
pub fn Fn(Paths:&Layout::Struct) -> Result<()> {
	let mut Roots:Vec<PathBuf> =
		vec![Path::new(Paths.Target).join(Paths.Extension)];

	// User roots follow the built-in root: a built-in id wins over a
	// user-installed one of the same id.
	// `HOME` is the POSIX spelling; native Windows shells set `USERPROFILE`
	// instead, so both roots are read before the user roots are skipped.
	match std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) {
		Some(Home) => {
			for Each in [".land", ".fiddee", ".vscode"] {
				Roots.push(Path::new(&Home).join(Each).join(Paths.Extension));
			}
		},

		None => {},
	}

	let mut Seen:HashSet<String> = HashSet::new();

	let mut All:Vec<Found> = Vec::new();

	let Excluded = crate::Artifact::Server::Candidate::Excluded();

	for (Index, Root) in Roots.iter().enumerate() {
		let Builtin = Index == 0;

		for Found { ID, Path, Manifest, .. } in Scan(Root) {
			// An excluded built-in is not shipped, so it is not described
			// either - even when an additive build left its directory behind.
			if Builtin {
				let Directory = Path::new(&Path)
					.file_name()
					.and_then(|Each| Each.to_str())
					.unwrap_or("");

				if Excluded.iter().any(|Each| Each == Directory) {
					continue;
				}
			}

			match Seen.insert(ID.clone()) {
				true => {
					All.push(Found { Builtin, ID, Manifest, Path });
				},

				false => {},
			}
		}
	}

	// The manifest is a generated file: directory order differs between
	// filesystems, so the rows are sorted by id to make the bytes a function
	// of the tree.
	All.sort_by(|A, B| A.ID.cmp(&B.ID));

	let Extensions:Vec<Value> = All
		.iter()
		.map(|Each| {
			// A built-in's location is recorded relative to the app root the
			// product serves (`<root>/extensions/<dir>`), never as the
			// staging path this run happened to write. The loader resolves it
			// against the real extensions root at run time, so the manifest is
			// valid in a `.app` bundle and in a dev tree alike.
			let Recorded = match Each.Builtin {
				true => {
					Path::new(&Each.Path)
						.file_name()
						.and_then(|Name| Name.to_str())
						.map(|Name| format!("{}/{}", Paths.Extension, Name))
						.unwrap_or_else(|| Each.Path.clone())
				},

				false => Each.Path.clone(),
			};

			json!({
				"builtin": Each.Builtin,
				"id": Each.ID,
				"manifest": Each.Manifest,
				"path": Recorded,
			})
		})
		.collect();

	let Blob = json!({
		"count": Extensions.len(),
		"extensions": Extensions,
		"version": 1,
	});

	let Destination = Path::new(Paths.Target).join("extensions.manifest.json");

	Write!(&Destination, serde_json::to_string(&Blob)?);

	println!(
		"extensions\t{} manifest(s) -> {}",
		All.len(),
		Destination.display()
	);

	Ok(())
}

/// Read every extension directory under one root.
fn Scan(Base:&Path) -> Vec<Found> {
	// Every extension directory is its own pair of small JSON reads, so the
	// scan runs on rayon's pool and the results keep the sorted directory
	// order, so a duplicate id resolves the same way on every filesystem.
	{
		let mut Eliminated:Vec<PathBuf> = Compositional::Recover! {
			Result: std::fs::read_dir(Base),

			Miss: return vec![],
		}
		.flatten()
		.map(|Each| Each.path())
		.filter(|Directory| Directory.is_dir())
		.collect();

		Eliminated.sort();

		Eliminated
	}
	.par_iter()
	.filter_map(|Directory:&PathBuf| -> Option<Found> {
		let Entry = match R!(Name(Directory)) {
			Some(Each) if !Each.starts_with('.') => Each.to_string(),

			_ => return None,
		};

		let Raw = Compositional::Recover! {
			Result: std::fs::read_to_string(Directory.join("package.json")),
			Miss: return None,
		};

		let mut Manifest:Value = Compositional::Recover! {
			Result: serde_json::from_str(&Raw),
			Miss: return None,
		};

		// `package.nls.json` holds the strings a manifest refers to as
		// `%key%`. Resolved here rather than at read time by the consumer,
		// so every consumer gets the same text.
		let NLS = R!(std::fs::read_to_string(Directory.join("package.nls.json"))
					.ok()
					.and_then(|Each| serde_json::from_str::<Value>(&Each).ok())
					.map(|Each| Messages(&Each))
					|> Default);

		if !NLS.is_empty() {
			Resolve(&mut Manifest, &NLS);
		}

		let Publisher = R!(Manifest
				|> Key("publisher")
				|> Texted
				|> Map(|Each| Each.to_string())
				|> Or(Entry
					.split('.')
					.next()
					.unwrap_or("unknown")
					.to_string()));

		let Name = R!(Manifest
				|> Key("name")
				|> Texted
				|> Map(|Each| Each.to_string())
				|> Or(Entry
					.split('.')
					.skip(1)
					.collect::<Vec<_>>()
					.join(".")));

		let Path = R!(Directory |> Lossy).replace('\\', "/");

		Some(Found {
			Builtin:false,

			ID:format!(
				"{}.{}",
				Publisher,
				(match Name.is_empty() {
					true => Entry.clone(),

					false => Name,
				})
			),

			Manifest,

			Path,
		})
	})
	.collect()
}

/// Flatten `package.nls.json` into `key -> message`, accepting a string or a
/// `{ "message": ... }` entry.
fn Messages(Source:&Value) -> Map<String, Value> {
	let mut Out = Map::new();

	match Source.as_object() {
		Some(Each) => {
			for (Key, Value) in Each {
				let Message = match Value {
					Value::String(Each) => Some(Each.clone()),

					Value::Object(Each) => {
						R!(Each |> Key("message") |> Texted |> Map(|Each| Each.to_string()))
					},

					_ => None,
				};

				match Message {
					Some(Message) => {
						Out.insert(Key.clone(), Value::String(Message));
					},

					None => {},
				}
			}
		},

		None => {},
	}

	Out
}

/// Replace `%key%` string values anywhere in the manifest tree.
fn Resolve(Value:&mut Value, NLS:&Map<String, Value>) {
	match Value {
		Value::String(Each) => {
			match Each.strip_prefix('%').and_then(|Each| Each.strip_suffix('%'))
			{
				Some(Key) => {
					match NLS.get(Key).and_then(|Each| Each.as_str()) {
						Some(Message) => {
							*Each = Message.to_string();
						},

						None => {},
					}
				},

				None => {},
			}
		},

		Value::Array(Each) => {
			for Each in Each {
				Resolve(Each, NLS);
			}
		},

		Value::Object(Each) => {
			for (_, Each) in Each {
				Resolve(Each, NLS);
			}
		},

		_ => {},
	}
}

/// The source root and output root one `main`/`browser` entry compiles from
/// and to.
///
/// `out/...` reads `src/`; `client/out/...` reads `client/src/`. A `dist/`
/// entry is a bundle and has no per-file roots, so it answers `None`. The
/// compile pass and the catalogue gate both call this, so the two cannot
/// disagree about where an extension's source lives.
pub fn Roots(Directory:&Path, Entry:&str) -> Option<(PathBuf, PathBuf)> {
	let Relative = Entry.trim_start_matches("./");

	let Prefix = match Relative.strip_prefix("out/") {
		Some(_) => String::new(),

		None => {
			match Relative.split_once("/out/") {
				Some((Prefix, _)) => Prefix.to_string(),

				None => return None,
			}
		},
	};

	let Base = match Prefix.is_empty() {
		true => Directory.to_path_buf(),

		false => Directory.join(&Prefix),
	};

	Some((Base.join("src"), Base.join("out")))
}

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
pub async fn Compile(Paths:&Layout::Struct) -> Result<()> {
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
			if let Some(Text) =
				Parsed.get(Field).and_then(|Each| Each.as_str())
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
			let Some((Source, Output)) = Roots(&Directory, &Relative) else {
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

			crate::Compiler::Run::Fn(
				crate::Configuration::Compile::Struct::Fn(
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
