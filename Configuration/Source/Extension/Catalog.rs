//! # Extension::Catalog: derive the built-in extension rows from the pinned manifests
//!
//! ## What this is
//!
//! One pass over the pinned upstream `extensions/*/package.json` files
//! producing `Store::Extension` rows: identifier, directory, version, declared
//! entry points and runtime dependencies.
//!
//! ## Why it exists
//!
//! The list of built-in extensions and the packages they need are knowledge
//! about the pinned source. Deriving them once into the store means the
//! compile step, the runtime-package placement, the package manifest gate and
//! the projection all read one answer instead of each re-scanning the tree or
//! carrying a hand-written list.
//!
//! ## What it refuses
//!
//! - A directory without a readable `package.json`: counted as skipped, never
//!   guessed at.
//! - A silent empty catalogue: the scanned and skipped counters travel with the
//!   rows into the projection metadata.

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

	let Entries = M!(Take_Ok_Or(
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
			M!(Take_Ok_Or(std::fs::read_to_string(&Manifest), Each, _, {
				Skipped += 1;

				continue;
			}));

		let Parsed:Value =
			M!(Take_Ok_Or(serde_json::from_str(&Raw), Each, _, {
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

		let Id = format!("{}.{}", Publisher, ExtensionName);

		Surfaces.extend(crate::Facts::Contribution::From(
			&Parsed,
			&Id,
			&format!("extensions/{Name}/package.json"),
		));

		Rows.push(Store::Extension::Type {
			Id:Id.clone(),

			Directory:Name,

			Publisher,

			Name:ExtensionName,

			Version,

			Main:Text("main"),

			Browser:Text("browser"),

			Dependencies,

			Derivation:"rest:extension-catalog".to_string(),
		});
	}

	Rows.sort_by(|A, B| A.Id.cmp(&B.Id));

	Surfaces.sort_by(|A, B| A.Id.cmp(&B.Id));

	Outcome { Rows, Surfaces, Scanned, Skipped }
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
pub fn Write(Store:&Path, Outcome:&Outcome) -> Result<usize, String> {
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

	let Raw = M!(Take_Ok_Or(
		std::fs::read_to_string(&Manifest),
		Each,
		_,
		return Vec::new()
	));

	let Parsed:Value =
		M!(Take_Ok_Or(serde_json::from_str(&Raw), Each, _, return Vec::new()));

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
