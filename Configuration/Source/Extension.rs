//! # Extension: derive the extension manifest from the trees
//!
//! ## What this is
//!
//! One document describing every extension the product can see: its id, its
//! directory, and its manifest with NLS placeholders resolved.
//!
//! ## Why it exists
//!
//! This derivation used to run in the consumer's build hook (Sky's
//! `BakeExtensionManifest`, 332 lines of Node), reading four roots with an
//! async `readFile` per extension, per build. Two things were wrong with that:
//!
//! - **It read a path nothing produces.** Its first root was
//!   `<Sky/Target>/Static/Application/extensions`, which the Sky pipeline has
//!   never created, so it reported "No extensions found" and shipped an empty
//!   stub while the derived tree held 100 extensions one directory away.
//! - **It left file handling to Node.** Every manifest is a small JSON read;
//!   doing them one at a time through the async FS is the slowest available
//!   way, and the answer is the same on every build.
//!
//! Reading them here means one process opens the files once, holds the parsed
//! documents in memory, resolves the placeholders there, and writes a single
//! document - and the roots are the ones the build actually made, not a path
//! supplied by a consumer.
//!
//! ## What it refuses
//!
//! - A silent empty manifest: the count is printed, so "0 extensions" is
//!   visible in the build log rather than discovered in a packaged app.
//! - A second id: the first root that declares an id wins, and later roots
//!   cannot displace it.
//!
//! ## Schema index
//!
//! `Extension` declares the operation and its one relation, the manifest list.

use std::{
	collections::HashSet,
	path::{Path, PathBuf},
};

use anyhow::Result;
use rayon::prelude::*;
use serde_json::{Map, Value, json};

use crate::Layout;

pub mod Catalog;

pub mod Packages;

/// One extension as the manifest records it.
struct Found {
	ID:String,

	Path:String,

	Manifest:Value,

	/// True when the extension came from the built-in tree (the placed
	/// product tree) rather than a user root.
	Builtin:bool,
}

/// Derive and write the extension manifest for the tree this build produced.
pub fn Fn(Paths:&Layout::Struct) -> Result<()> {
	let mut Roots:Vec<PathBuf> =
		vec![Path::new(Paths.Target).join(Paths.Extension)];

	// The user's own extension roots, in the order the consumer used: a
	// built-in id wins over a user-installed one of the same id.
	match std::env::var_os("HOME") {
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
					All.push(Found { ID, Path, Manifest, Builtin });
				},

				false => {},
			}
		}
	}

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
				"id": Each.ID,
				"path": Recorded,
				"builtin": Each.Builtin,
				"manifest": Each.Manifest,
			})
		})
		.collect();

	let Blob = json!({
		"version": 1,
		"count": Extensions.len(),
		"extensions": Extensions,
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
	let Entries = Backplane::Recover! {
		Result: std::fs::read_dir(Base),

		Miss: return vec![],
	};

	let Directories:Vec<PathBuf> = Entries
		.flatten()
		.map(|Each| Each.path())
		.filter(|Directory| Directory.is_dir())
		.collect();

	// Every extension directory is its own pair of small JSON reads, so the
	// scan runs on rayon's pool and the results keep the directory order.
	Directories
		.par_iter()
		.filter_map(|Directory:&PathBuf| -> Option<Found> {
			let Entry = match R!(Name(Directory)) {
				Some(Each) if !Each.starts_with('.') => Each.to_string(),

				_ => return None,
			};

			let Raw = Backplane::Recover! {
				Result: std::fs::read_to_string(Directory.join("package.json")),
				Miss: return None,
			};

			let mut Manifest:Value = Backplane::Recover! {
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

			let Name = match Name.is_empty() {
				true => Entry.clone(),

				false => Name,
			};

			Some(Found {
				ID:format!("{}.{}", Publisher, Name),

				Path:Directory.to_string_lossy().to_string(),

				Manifest,

				Builtin:false,
			})
		})
		.collect()
}

/// Flatten `package.nls.json` into `key -> message`.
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

/// Replace `%key%` placeholders anywhere in the manifest.
fn Resolve(Value:&mut Value, NLS:&Map<String, Value>) {
	match Value {
		Value::String(Each) => {
			let Trimmed =
				Each.strip_prefix('%').and_then(|Each| Each.strip_suffix('%'));

			match Trimmed {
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

/// The source root and output root one `main` entry compiles from and to.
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
/// ## What this is
///
/// A built-in extension declares a node `main` either under `out/`
/// (`./out/main`, `./out/extension`) or under a nested client tree
/// (`./client/out/node/htmlClientMain`). The source root is the directory
/// before `out/` with `src` in place of `out`: `out/` reads `src/`,
/// `client/out/` reads `client/src/`. Each root compiles with the same compiler
/// the editor tree uses; a `dist/` entry is a bundle and is counted, not
/// guessed at.
///
/// ## Why it exists
///
/// Measured on the built tree: twelve built-ins had no entry at all, so the
/// workbench rendered and those extensions could never activate. The manifest
/// is derived before this pass, and an entry that already exists is counted
/// without recompiling.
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

		let Parsed:Value = match serde_json::from_str(&Read!(&Manifest)) {
			Ok(Each) => Each,

			Err(_) => continue,
		};

		let DirectoryName = Directory
			.file_name()
			.and_then(|Name| Name.to_str())
			.unwrap_or("?")
			.to_string();

		// The node host runs `main`; `browser` is the web-worker entry the
		// workbench does not use in this product.
		let Some(Entry) = R!(Parsed |> Key("main") |> Texted) else {
			continue;
		};

		let Relative = Entry.trim_start_matches("./").to_string();

		// Already built (incremental run): the entry or its `.js` is there.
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
				"extensions	warn: {} declares main {} but has no {}",
				DirectoryName,
				Relative,
				Source.display()
			);

			continue;
		}

		let Options = crate::Configuration::Compile::Struct::Fn(
			vec![vec![Source.to_string_lossy().to_string()]],
			vec![
				"node_modules".to_string(),
				".d.ts".to_string(),
				"/test/".to_string(),
			],
			Output.to_string_lossy().to_string(),
		);

		crate::Compiler::Run::Fn(Options, false).await?;

		Built += 1;
	}

	println!(
		"extensions	{} compiled from src, {} already present, {} missing \
		 source, {} left to a bundler",
		Built, Ready, Missing, Bundled
	);

	Ok(())
}
