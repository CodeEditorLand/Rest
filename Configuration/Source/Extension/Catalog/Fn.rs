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

	for Entry in Entries.flatten() {
		let Directory = Entry.path();

		if !Directory.is_dir() {
			continue;
		}

		let Name = R!(Let_Some(
			Directory
				.file_name()
				.and_then(|Each| Each.to_str())
				.map(str::to_string),

			Name,

			{
				continue;
			}
		));

		if Name.starts_with('.') || Name == "node_modules" {
			continue;
		}

		Scanned += 1;

		let Some(Parsed) = crate::Modules::Manifest::Read_At(&Directory) else {
			Skipped += 1;

			continue;
		};

		let Manifest = Hosted::ExtensionManifest::Parse(&Name, &Parsed);

		let Publisher = Manifest.Publisher.clone();

		let ExtensionName = Manifest.Name.clone();

		let Version = Manifest.Version.clone();

		let mut Dependencies = Dependencies_Of::Fn(&Parsed);

		// The json/css/html language servers are separate Node packages under
		// `<extension>/server` with their own runtime dependencies (for
		// example `vscode-json-languageservice`). They are not declared by the
		// extension's top-level manifest, so fold them into the row or package
		// placement never stages them and the forked server exits with
		// MODULE_NOT_FOUND.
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

		Surfaces.extend(crate::Fact::Surface::Contribution::From(
			&Parsed,

			&ID,

			&format!("extensions/{Name}/package.json"),
		));

		Rows.push(Store::Interface::Extension::Type {
			Browser:Manifest.Browser.clone(),

			Dependencies,

			Derivation:"rest:extension-catalog".to_string(),

			Directory:Name,

			ID:ID.clone(),

			Main:Manifest.Main.clone(),

			Name:ExtensionName,

			Publisher,

			Version,
		});
	}

	Rows.sort_by(|A, B| A.ID.cmp(&B.ID));

	Surfaces.sort_by(|A, B| A.ID.cmp(&B.ID));

	Outcome { Rows, Scanned, Skipped, Surfaces }
}

use std::path::Path;

use crate::Layout;

use super::{Dependencies_Of, Outcome::Struct as Outcome};
