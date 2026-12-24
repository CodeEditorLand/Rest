//! # Extension::Catalog::Fn: derive the built-in extension rows
//!
//! ## Contract
//!
//! - `Fn(&Layout::Struct) -> Outcome`: scans `extensions/*/package.json` under
//!   the pinned dependency root and produces one extension row per manifest
//!   plus its contribution surfaces; returns an empty `Outcome` when the root
//!   cannot be read.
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

		let Manifest = Directory.join("package.json");

		let Raw =
			R!(Take_Ok_Or(std::fs::read_to_string(&Manifest), Each, _, {
				Skipped += 1;

				continue;
			}));

		let Parsed:Value =
			R!(Take_Ok_Or(serde_json::from_str(&Raw), Each, _, {
				Skipped += 1;

				continue;
			}));

		let Text = |Key:&str| -> Option<String> {
			Parsed
				.get(Key)
				.and_then(|Each| Each.as_str())
				.filter(|Each| !Each.is_empty())
				.map(str::to_string)
		};

		let Publisher = Text("publisher").unwrap_or_else(|| {
			Name.split('.').next().unwrap_or("unknown").to_string()
		});

		let ExtensionName = Text("name").unwrap_or_else(|| Name.clone());

		let Version = Text("version").unwrap_or_else(|| "0.0.0".to_string());

		let Dependencies = Dependencies_Of::Fn(&Parsed);

		let ID = format!("{}.{}", Publisher, ExtensionName);

		Surfaces.extend(crate::Fact::Surface::Contribution::From(
			&Parsed,
			&ID,
			&format!("extensions/{Name}/package.json"),
		));

		Rows.push(Store::Interface::Extension::Type {
			Browser:Text("browser"),

			Dependencies,

			Derivation:"rest:extension-catalog".to_string(),

			Directory:Name,

			ID:ID.clone(),

			Main:Text("main"),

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

use serde_json::Value;

use crate::Layout;

use super::Dependencies_Of;
use super::Outcome::Struct as Outcome;
