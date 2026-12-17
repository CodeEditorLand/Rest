//! # Extension::Packages: place the runtime packages the built-ins import
//!
//! ## What this is
//!
//! Resolves the dependency closure of the shipped built-in extensions from the
//! workspace `node_modules` and copies each package into
//! `<Target>/extensions/node_modules/<name>`, the directory a node extension
//! resolves bare imports against.
//!
//! ## Why it exists
//!
//! A built-in node extension is compiled per file: its relative imports become
//! sibling modules and its bare imports stay as written. Upstream ships the
//! packages they name in `extensions/node_modules`; without that directory the
//! extension throws `ERR_MODULE_NOT_FOUND` the moment it activates. The
//! dependency names are not a list written here: they come from the derived
//! `Extension` rows (the store, or the same derivation when the store is
//! absent), so the package manifest gate and this placement cannot disagree.
//!
//! ## What it refuses
//!
//! - A dependency that resolves to no installed package: reported by name and
//!   counted, never silently dropped.
//! - A transitive dependency that is missing: reported the same way.

use std::path::{Path, PathBuf};

use crate::Layout;

/// One resolved package: its name and the directory it was found in.
struct Package {
	Name:String,

	Directory:PathBuf,
}

/// Place every runtime package the shipped built-ins depend on.
pub fn Fn(Paths:&Layout::Struct) -> anyhow::Result<()> {
	let mut Rows = match std::env::var("LAND_STORE") {
		Ok(Store) => {
			Store::Extension::Read(Path::new(&Store)).unwrap_or_default()
		},

		Err(_) => {
			Store::Extension::Read(Path::new(
				&crate::CLI::Dispatch::Store::Path(),
			))
			.unwrap_or_default()
		},
	};

	if Rows.is_empty() {
		Rows =
			crate::Extension::Catalog::Fn(&crate::Layout::Default::Fn()).Rows;
	}

	let Excluded = crate::Artifact::Server::Candidate::Excluded();

	let mut Names =
		crate::Extension::Catalog::Dependency_Names(&Rows, &Excluded);

	// Packages the pinned editor aliases to another directory name (the
	// shared tsserver among them): the extension resolves the placed name.
	let Shared =
		crate::Extension::Catalog::Shared(&crate::Layout::Default::Fn());

	for (Package, _) in &Shared {
		if !Names.iter().any(|Each| Each == Package) {
			Names.push(Package.clone());
		}
	}

	let Renamed:Vec<(String, String)> = Shared;

	Names.sort();

	let mut Roots:Vec<PathBuf> = Vec::new();

	let mut Cursor = std::env::current_dir().ok();

	while let Some(Directory) = Cursor {
		let NodeModules = Directory.join("node_modules");

		if NodeModules.is_dir() {
			Roots.push(NodeModules);
		}

		Cursor = Directory.parent().map(|Each| Each.to_path_buf());
	}

	let mut Resolved:Vec<Package> = Vec::new();

	let mut Missing:Vec<String> = Vec::new();

	let mut Queue:Vec<String> = Names.clone();

	while let Some(Name) = Queue.pop() {
		if Resolved.iter().any(|Each| Each.Name == Name)
			|| Missing.contains(&Name)
		{
			continue;
		}

		let Some(Directory) = Roots
			.iter()
			.map(|Root| Root.join(&Name))
			.find(|Directory| Directory.join("package.json").is_file())
		else {
			Missing.push(Name);

			continue;
		};

		// The package's own runtime dependencies join the closure: a hoisted
		// install keeps them as siblings, so one level of walk reaches them.
		if let Ok(Raw) = std::fs::read_to_string(Directory.join("package.json"))
		{
			if let Ok(Parsed) = serde_json::from_str::<serde_json::Value>(&Raw)
			{
				if let Some(Map) =
					Parsed.get("dependencies").and_then(|Each| Each.as_object())
				{
					for Child in Map.keys() {
						if !Queue.contains(Child) {
							Queue.push(Child.clone());
						}
					}
				}
			}
		}

		Resolved.push(Package { Name, Directory });
	}

	let Destination =
		Path::new(Paths.Target).join(Paths.Extension).join("node_modules");

	let mut Placed = 0usize;

	let mut Failed = 0usize;

	for Each in &Resolved {
		let Alias = Renamed
			.iter()
			.find(|(Package, _)| Package == &Each.Name)
			.map(|(_, Alias)| Alias.clone())
			.unwrap_or_else(|| Each.Name.clone());

		let To = Destination.join(&Alias);

		let Candidate = crate::Artifact::Candidate {
			From:Each.Directory.to_string_lossy().to_string(),

			To:To.to_string_lossy().to_string(),

			Recursive:true,

			Force:true,

			Exclude:Vec::new(),
		};

		match crate::Artifact::Fn(std::slice::from_ref(&Candidate)) {
			crate::Artifact::Outcome::Published(_)
			| crate::Artifact::Outcome::Unchanged(_) => {
				Placed += 1;
			},

			crate::Artifact::Outcome::Missing
			| crate::Artifact::Outcome::Conflict(_)
			| crate::Artifact::Outcome::Refused(_) => {
				Failed += 1;

				println!(
					"extensions\twarn: package {} did not place at {}",
					Each.Name,
					To.display()
				);
			},
		}
	}

	for Name in &Missing {
		println!(
			"extensions\twarn: dependency {Name} is not installed in the \
			 workspace node_modules"
		);
	}

	println!(
		"extensions\t{} runtime package(s) placed, {} missing, {} failed",
		Placed,
		Missing.len(),
		Failed
	);

	Ok(())
}
