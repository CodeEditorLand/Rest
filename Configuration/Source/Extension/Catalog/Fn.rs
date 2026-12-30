//! # Extension::Catalog::Fn: derive the built-in extension rows
//!
//! ## Contract
//!
//! - `Fn(&Layout::Struct) -> Outcome`: scans `extensions/*/package.json` under
//!   the pinned dependency root and produces one extension row per manifest
//!   plus its contribution surfaces; a row's dependencies also include those
//!   declared by a nested `<extension>/server/package.json` when present.
//!   Returns an empty `Outcome` when the root cannot be read.
//! - Refuses a directory without a readable or parseable `package.json` by
//!   counting it as skipped, never guessing (mechanism: `Option`/`Skipped`).
//!
//! ## Limits
//!
//! - A missing or unreadable dependency root yields an empty `Outcome` rather
//!   than an error.
//! - `Fn` skips hidden directories and `node_modules`.

/// Derive the extension rows from the pinned upstream tree.
pub fn Fn(Paths:&Layout::Struct) -> Outcome {
	let Root = Path::new(Paths.Dependency).join(Paths.Extension);

	let mut Rows:Vec<Store::Interface::Extension::Type> = Vec::new();

	let mut Surfaces:Vec<Store::Inventory::Surface::Type> = Vec::new();

	let mut Scanned = 0usize;

	let mut Skipped = 0usize;

	let Entries = R!(Take_Ok_Or(
		std::fs::read_dir(&Root),
		Each,
		_,
		return Outcome { Rows, Surfaces, Scanned, Skipped }
	));

	let mut Directories:Vec<(String, std::path::PathBuf)> = Vec::new();

	for Entry in Entries.flatten() {
		let Directory = Entry.path();

		if !Directory.is_dir() {
			continue;
		}

		let Some(Name) = Directory
			.file_name()
			.and_then(|Each| Each.to_str())
			.map(str::to_string)
		else {
			continue;
		};

		if Name.starts_with('.') || Name == "node_modules" {
			continue;
		}

		Directories.push((Name, Directory));
	}

	// Each extension directory is independent; read and derive its row and
	// surfaces concurrently on the shared Hosted Rayon pool (wasm sequential)
	// and fold below; rows and surfaces are sorted by ID afterwards.
	let Scan_One = |Name:&str,
	                Directory:&Path|
	 -> Option<(
		Store::Interface::Extension::Type,
		Vec<Store::Inventory::Surface::Type>,
	)> {
		let Parsed = crate::Modules::Manifest::Read_At(Directory)?;

		let Manifest = Hosted::ExtensionManifest::Parse(Name, &Parsed);

		let Publisher = Manifest.Publisher.clone();

		let ExtensionName = Manifest.Name.clone();

		let Version = Manifest.Version.clone();

		let mut Dependencies = Dependencies_Of::Fn(&Parsed);

		if let Some(Server) =
			crate::Modules::Manifest::Read_At(&Directory.join("server"))
		{
			for Dependency in Dependencies_Of::Fn(&Server) {
				if !Dependencies.contains(&Dependency) {
					Dependencies.push(Dependency);
				}
			}

			Dependencies.sort();
		}

		let ID = Manifest.ID.clone();

		let File_Surfaces = crate::Fact::Surface::Contribution::From(
			&Parsed,
			&ID,
			&format!("extensions/{Name}/package.json"),
		);

		let Row = Store::Interface::Extension::Type {
			Browser:Manifest.Browser.clone(),

			Dependencies,

			Derivation:"rest:extension-catalog".to_string(),

			Directory:Name.to_string(),

			ID:ID.clone(),

			Main:Manifest.Main.clone(),

			Name:ExtensionName,

			Publisher,

			Version,
		};

		Some((Row, File_Surfaces))
	};

	#[cfg(not(target_family = "wasm"))]
	let Outcomes:Vec<Option<(
		Store::Interface::Extension::Type,
		Vec<Store::Inventory::Surface::Type>,
	)>> = Hosted::Execution::Rayon::Map(&Directories, |(Name, Directory)| {
		Scan_One(Name, Directory)
	});

	#[cfg(target_family = "wasm")]
	let Outcomes:Vec<Option<(
		Store::Interface::Extension::Type,
		Vec<Store::Inventory::Surface::Type>,
	)>> = Directories
		.iter()
		.map(|(Name, Directory)| Scan_One(Name, Directory))
		.collect();

	let mut Scanned = 0usize;

	let mut Skipped = 0usize;

	for Outcome in Outcomes {
		Scanned += 1;

		match Outcome {
			Some((Row, File_Surfaces)) => {
				Rows.push(Row);

				Surfaces.extend(File_Surfaces);
			},

			None => Skipped += 1,
		}
	}
	Rows.sort_by(|A, B| A.ID.cmp(&B.ID));

	Surfaces.sort_by(|A, B| A.ID.cmp(&B.ID));

	Outcome { Rows, Scanned, Skipped, Surfaces }
}

use std::path::Path;

use crate::Layout;
use super::{Dependencies_Of, Outcome::Struct as Outcome};

#[cfg(test)]
mod Test {
	use super::Fn;
	use crate::Layout;

	fn Scratch(Name:&str) -> (std::path::PathBuf, Layout::Struct) {
		let Root = std::env::temp_dir().join(format!(
			"land-extension-catalog-{Name}-{}",
			std::process::id()
		));

		let _ = std::fs::remove_dir_all(&Root);

		let Extensions = Root.join("extensions");

		std::fs::create_dir_all(Extensions.join("ExtA")).expect("create ExtA");

		std::fs::create_dir_all(Extensions.join("ExtB")).expect("create ExtB");

		std::fs::write(
			Extensions.join("ExtA/package.json"),
			r#"{"name":"ext-a","publisher":"test","version":"1.0.0","contributes":{"commands":[{"command":"test.alpha","title":"Alpha"}]}}"#,
		)
		.expect("write ExtA manifest");

		std::fs::write(Extensions.join("ExtB/package.json"), "{ not json")
			.expect("write ExtB manifest");

		let Dependency:&'static str =
			Box::leak(Root.to_string_lossy().into_owned().into_boxed_str());

		let Paths = Layout::Struct {
			Dependency,

			Target:"Target",

			Source:"src",

			Out:"out",

			Extension:"extensions",
		};

		(Root, Paths)
	}

	#[test]
	fn parallel_catalog_scan_matches_repeated_and_concurrent_results() {
		let (Root, Paths) = Scratch("parallel");

		let Sequential = Fn(&Paths);

		let Again = Fn(&Paths);

		assert_eq!(Sequential.Scanned, 2);

		assert_eq!(Sequential.Skipped, 1);

		assert_eq!(Sequential.Rows.len(), 1);

		let Row_Ids:Vec<String> = Sequential
			.Rows
			.iter()
			.map(|Each| Each.ID.clone())
			.collect();

		let Surface_Ids:Vec<String> = Sequential
			.Surfaces
			.iter()
			.map(|Each| Each.ID.clone())
			.collect();

		assert_eq!(Again.Scanned, Sequential.Scanned);

		assert_eq!(Again.Skipped, Sequential.Skipped);

		assert_eq!(
			Again.Rows.iter().map(|Each| Each.ID.clone()).collect::<Vec<_>>(),
			Row_Ids
		);

		assert_eq!(
			Again
				.Surfaces
				.iter()
				.map(|Each| Each.ID.clone())
				.collect::<Vec<_>>(),
			Surface_Ids
		);

		let Concurrent:Vec<_> = std::thread::scope(|Scope| {
			let Handles:Vec<_> =
				(0..4).map(|_| Scope.spawn(|| Fn(&Paths))).collect();

			Handles
				.into_iter()
				.map(|Handle| Handle.join().expect("catalog worker"))
				.collect()
		});

		for Each in Concurrent {
			assert_eq!(Each.Scanned, Sequential.Scanned);

			assert_eq!(Each.Skipped, Sequential.Skipped);

			assert_eq!(
				Each.Rows.iter().map(|Each| Each.ID.clone()).collect::<Vec<_>>(),
				Row_Ids
			);

			assert_eq!(
				Each.Surfaces
					.iter()
					.map(|Each| Each.ID.clone())
					.collect::<Vec<_>>(),
				Surface_Ids
			);
		}

		let _ = std::fs::remove_dir_all(&Root);
	}
}
