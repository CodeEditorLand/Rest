//! # Extension::Catalog: derive the built-in extension rows from the pinned manifests
//!
//! ## Contract
//!
//! - `Outcome`: the derived extension `Rows`, contribution `Surfaces`,
//!   `Scanned` directory count and `Skipped` manifest count.
//! - `Fn(&Layout::Struct) -> Outcome`: scans `extensions/*/package.json` under
//!   the pinned dependency root and produces one extension row per manifest
//!   plus its contribution surfaces; returns an empty `Outcome` when the root
//!   cannot be read.
//! - `Write(&Path, &Outcome) -> Result<usize, String>`: writes the rows into
//!   the store's `extensions` projection with the scanned and skipped counts.
//! - `Shared(&Layout::Struct) -> Vec<(String, String)>`: reads the pinned
//!   `package.json` `npm:` aliases as `(package, placed name)`, keeping only
//!   the leaf of an alias chain, sorted.
//! - `Dependency_Names(&[Store::Extension::Type], &[String]) -> Vec<String>`:
//!   the distinct package names the non-excluded rows depend on, sorted.
//! - Refuses a directory without a readable or parseable `package.json` by
//!   counting it as skipped, never guessing (mechanism: `Option`/`Skipped`).
//! - Refuses a store write error with the store's message (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - A missing or unreadable dependency root yields an empty `Outcome` rather
//!   than an error.
//! - `Shared` yields no aliases when the pinned `package.json` is missing or
//!   unparseable.
//! - `Fn` skips hidden directories and `node_modules`.
//!
//! Because: the built-in extension list and its packages are knowledge about
//! the pinned source, so deriving them once lets the compile, placement and
//! gate steps read one answer.

use std::path::Path;

use serde_json::Value;

use crate::Layout;

/// The rows one derivation produced and the coverage of the pass.
pub struct Outcome {
	/// One row per pinned extension directory with a manifest.
	pub Rows:Vec<Store::Extension::Type>,

	/// One surface per `contributes` entry across the manifests.
	pub Surfaces:Vec<Store::Surface::Type>,

	/// Directories examined under the extensions root.
	pub Scanned:usize,

	/// Directories skipped (no manifest, unreadable or unparseable).
	pub Skipped:usize,
}

/// Derive the extension rows from the pinned upstream tree.
pub fn Fn(Paths:&Layout::Struct) -> Outcome {
	let Root = Path::new(Paths.Dependency).join(Paths.Extension);

	let mut Rows:Vec<Store::Extension::Type> = Vec::new();

	let mut Surfaces:Vec<Store::Surface::Type> = Vec::new();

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

		let Dependencies = Dependencies_Of(&Parsed);

		let ID = format!("{}.{}", Publisher, ExtensionName);

		Surfaces.extend(crate::Fact::Contribution::From(
			&Parsed,
			&ID,
			&format!("extensions/{Name}/package.json"),
		));

		Rows.push(Store::Extension::Type {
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

/// The declared runtime dependencies of one manifest as sorted `name@range`.
fn Dependencies_Of(Parsed:&Value) -> Vec<String> {
	let mut Out:Vec<String> = Vec::new();

	if let Some(Map) =
		Parsed.get("dependencies").and_then(|Each| Each.as_object())
	{
		for (Name, Range) in Map {
			let Range = Range.as_str().unwrap_or("*");

			Out.push(format!("{Name}@{Range}"));
		}
	}

	Out.sort();

	Out
}

/// Write the derived rows into the store under the `extensions` projection.
///
/// # Errors
///
/// Returns the store's error message when the rows cannot be written.
pub fn Write(Store:&Path, Outcome:&Outcome) -> Result<usize, String> {
	// R17: never create the store from a facts run when it is absent.
	if !Store.is_file() {
		return Ok(0);
	}

	Store::Extension::Write_With(
		Store,
		&Outcome.Rows,
		Outcome.Scanned,
		Outcome.Skipped,
		"rest:extension-catalog",
		"extensions",
	)
}

/// Shared runtime packages the pinned editor aliases, as `(package, placed
/// name)`.
///
/// A manifest entry such as `"typescript":
/// "npm:@typescript/typescript6@^6.0.2"` names a package to install under
/// another directory name; the extension resolves the placed name, so the
/// placement has to honour the alias instead of a hardcoded pair.
pub fn Shared(Paths:&Layout::Struct) -> Vec<(String, String)> {
	let Manifest = Path::new(Paths.Dependency).join("package.json");

	let Raw = R!(Take_Ok_Or(
		std::fs::read_to_string(&Manifest),
		Each,
		_,
		return Vec::new()
	));

	let Parsed:Value =
		R!(Take_Ok_Or(serde_json::from_str(&Raw), Each, _, return Vec::new()));

	let mut Aliases:Vec<(String, String)> = Vec::new();

	for Section in ["dependencies", "devDependencies"] {
		let Map = R!(Let_Some(
			Parsed.get(Section).and_then(|Each| Each.as_object()),
			Map,
			{
				continue;
			}
		));

		for (Name, Value) in Map {
			let Alias = R!(Let_Some(
				Value.as_str().and_then(|Each| Each.strip_prefix("npm:")),
				Alias,
				{
					continue;
				}
			));

			let Package = match Alias.rsplit_once('@') {
				Some((Each, _)) if !Each.is_empty() => Each.to_string(),

				_ => Alias.to_string(),
			};

			if !Aliases.iter().any(|(Each, _)| Each == &Package) {
				Aliases.push((Package, Name.clone()));
			}
		}
	}

	// A build-tool alias chain (`@typescript/native -> typescript`, `typescript
	// -> @typescript/typescript6`) resolves only its leaf: the placed name an
	// extension resolves at run time is the one no other alias installs over.
	let mut Out:Vec<(String, String)> = Aliases
		.iter()
		.filter(|(Package, Placed)| {
			!Aliases.iter().any(|(Other, Each)| {
				Other != Package && Each == Package && Each != Placed
			})
		})
		.cloned()
		.collect();

	Out.sort();

	Out
}

/// The distinct package names the shipped extensions depend on, sorted.
///
/// `Excluded` carries the directory names the product does not ship (the
/// `BuiltIn` exclusion family), so an excluded extension's packages do not
/// leak into the dependency set.
pub fn Dependency_Names(
	Rows:&[Store::Extension::Type],

	Excluded:&[String],
) -> Vec<String> {
	let mut Names:Vec<String> = Vec::new();

	for Row in Rows {
		if Excluded.iter().any(|Each| Each == &Row.Directory) {
			continue;
		}

		for Dependency in &Row.Dependencies {
			let Name = Dependency
				.rsplit_once('@')
				.map(|(Name, _)| Name.to_string())
				.unwrap_or_else(|| Dependency.clone());

			if !Names.contains(&Name) {
				Names.push(Name);
			}
		}
	}

	Names.sort();

	Names
}
