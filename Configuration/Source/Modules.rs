//! # Modules: place the node packages a derived set names
//!
//! ## What this is
//!
//! Resolves the dependency closure of a derived package-name set from the
//! workspace `node_modules` (walking up from the working directory) and copies
//! each package into a destination `node_modules` directory, honouring an
//! optional `(package, placed name)` alias list.
//!
//! ## Why it exists
//!
//! Two placements need the same closure walk: the built-in extensions' runtime
//! packages (`extensions/node_modules`) and the node server's runtime packages
//! (`node_modules` beside `out/`). One implementation means one resolution
//! rule, one missing-package report and one copy path.
//!
//! ## What it refuses
//!
//! - A package that resolves to no installed directory: reported by name and
//!   counted, never silently dropped.
//! - A transitive dependency that is missing: reported the same way.

use std::path::{Path, PathBuf};

/// One resolved package: its name and the directory it was found in.
struct Package {
	Name:String,

	Directory:PathBuf,
}

/// The `node_modules` directories on the path from the working directory to
/// the filesystem root that exist.
fn Roots() -> Vec<PathBuf> {
	let mut Roots:Vec<PathBuf> = Vec::new();

	let mut Cursor = std::env::current_dir().ok();

	while let Some(Directory) = Cursor {
		let NodeModules = Directory.join("node_modules");

		if NodeModules.is_dir() {
			Roots.push(NodeModules);
		}

		Cursor = Directory.parent().map(|Each| Each.to_path_buf());
	}

	Roots
}

/// Whether a package resolves from the workspace `node_modules`.
pub fn Resolves(Name:&str) -> bool {
	Roots()
		.iter()
		.any(|Root| Root.join(Name).join("package.json").is_file())
}

/// Place every package in the closure of `Names` into `Destination`.
pub fn Place(
	Names:&[String],

	Destination:&Path,

	Aliases:&[(String, String)],
) -> anyhow::Result<()> {
	let Roots = Roots();

	let mut Resolved:Vec<Package> = Vec::new();

	let mut Missing:Vec<String> = Vec::new();

	let mut Queue:Vec<String> = Names.to_vec();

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
		if let Ok(Raw) = std::fs::read_to_string(Directory.join("package.json")) {
			if let Ok(Parsed) = serde_json::from_str::<serde_json::Value>(&Raw)
			{
				if let Some(Map) = Parsed
					.get("dependencies")
					.and_then(|Each| Each.as_object())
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

	let mut Placed = 0usize;

	let mut Failed = 0usize;

	for Each in &Resolved {
		let Alias = Aliases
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
					"modules\twarn: package {} did not place at {}",
					Each.Name,
					To.display()
				);
			},
		}
	}

	for Name in &Missing {
		println!(
			"modules\twarn: dependency {Name} is not installed in the \
			 workspace node_modules"
		);
	}

	println!(
		"modules\t{} package(s) placed at {}, {} missing, {} failed",
		Placed,
		Destination.display(),
		Missing.len(),
		Failed
	);

	Ok(())
}
