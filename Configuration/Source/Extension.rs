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

/// One extension as the manifest records it.
struct Found {
	Id:String,

	Path:String,

	Manifest:Value,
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

	for Each in &Roots {
		for Found { Id, Path, Manifest } in Scan(Each) {
			match Seen.insert(Id.clone()) {
				true => All.push(Found { Id, Path, Manifest }),

				false => {},
			}
		}
	}

	let Extensions:Vec<Value> = All
		.iter()
		.map(|Each| {
			json!({
				"id": Each.Id,
				"path": Each.Path,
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
	let Entries = match std::fs::read_dir(Base) {
		Ok(Each) => Each,

		Err(_) => return vec![],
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

			let Raw =
				match std::fs::read_to_string(Directory.join("package.json")) {
					Ok(Each) => Each,

					Err(_) => return None,
				};

			let mut Manifest:Value = match serde_json::from_str(&Raw) {
				Ok(Each) => Each,

				Err(_) => return None,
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
				Id:format!("{}.{}", Publisher, Name),

				Path:Directory.to_string_lossy().to_string(),

				Manifest,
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

/// Compile built-in extensions whose manifest entry is `out/...`.
///
/// ## What this is
///
/// Eight of the twenty-one declared entry points are plain per-file `out/`
/// targets, which this crate's compiler already produces for the editor. The
/// other thirteen declare `dist/...`, which are esbuild bundles with their own
/// externals; those are counted and left to a bundler rather than guessed at.
///
/// ## Why it exists
///
/// Measured on the built tree: every extension entry was missing, so the
/// workbench rendered and no built-in extension could activate.
pub async fn Compile(Paths:&Layout::Struct) -> Result<()> {
	let Base = std::path::Path::new(Paths.Target).join(Paths.Extension);

	let mut Built = 0usize;

	let mut Bundled = 0usize;

	for Each in std::fs::read_dir(&Base)? {
		let Directory = Each?.path();

		let Manifest = Directory.join("package.json");

		if !Manifest.is_file() {
			continue;
		}

		let Parsed:Value = match serde_json::from_str(&Read!(&Manifest)) {
			Ok(Each) => Each,

			Err(_) => continue,
		};

		let Entry = R!(Parsed
			|> Key("browser")
			|> Texted
			|> Or_Else(|| R!(Parsed |> Key("main") |> Texted)));

		let Some(Entry) = Entry else {
			continue;
		};

		let Relative = Entry.trim_start_matches("./");

		// The source directory is read once: it decides both whether this
		// extension is compilable and what the compile is told to read, and
		// computing it twice is how the two answers drift.
		let Source = Join!(&Directory, "src");

		// Only per-file `out/` targets: a `dist/` entry is a bundle.
		if !Relative.starts_with("out/")
			|| !std::path::Path::new(&Source).is_dir()
		{
			Bundled += 1;

			continue;
		}

		let Options = crate::Configuration::Compile::Struct::Fn(
			vec![vec![Source]],
			vec![
				"node_modules".to_string(),
				".d.ts".to_string(),
				"/test/".to_string(),
			],
			Join!(&Directory, "out"),
		);

		crate::Compiler::Run::Fn(Options, false).await?;

		Built += 1;
	}

	println!(
		"extensions\t{} compiled from src, {} left to a bundler",
		Built, Bundled
	);

	Ok(())
}
