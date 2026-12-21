//! # Modules: place the node packages a derived set names
//!
//! ## Contract
//!
//! - `Resolves(<Name>) -> bool`: whether `<Name>/package.json` exists in a
//!   `node_modules` directory on the path from the working directory to the
//!   filesystem root.
//! - `Place(<Names>, <Destination>, <Aliases>) -> anyhow::Result<()>`: resolves
//!   the dependency closure of `<Names>` from the workspace `node_modules`,
//!   copies each package into `<Destination>/<name>` (or its alias) and prints
//!   the placed, missing and failed counts.
//! - `MUST` follow each package's `dependencies` keys into the closure
//!   (mechanism: queue of package names).
//! - `MUST` skip what a placed package never needs at runtime: source maps
//!   (`*.map`), type declarations (`*.d.ts`), nested `node_modules` (the
//!   closure places every dependency flat), native build intermediates (`obj/`,
//!   `obj.target/`), and platform prebuild directories for every platform other
//!   than the build host (mechanism: `Exclusions`).
//! - `MUST` honour an alias `(package, placed name)` for the destination name
//!   (mechanism: `Aliases` lookup).
//! - Refuses a package that resolves to no installed directory as a silent
//!   drop: it is recorded in `Missing` and reported by name (mechanism:
//!   `Let_Some` fallback + warning loop).
//! - Refuses a failed copy as silent: the package is counted in `Failed` and
//!   warned (mechanism: `match` on `Artifact::Outcome`).
//!
//! ## Limits
//!
//! - Does not fail the call on a missing package: it records and reports it,
//!   then returns `Ok(())`.
//! - Does not read a lockfile or resolve versions; it copies whatever directory
//!   exists at the first matching `node_modules` root.
//! - Does not verify a copied package's integrity.
//!
//! Because: two placements need the same closure walk; one implementation
//! means one resolution rule, one missing-package report and one copy path.

use std::path::{Path, PathBuf};

/// One resolved package: its name and the directory it was found in.
struct Package {
	/// The package name as resolved from `node_modules`.
	Name:String,

	/// The installed package directory.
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
	Roots().iter().any(|Root| Root.join(Name).join("package.json").is_file())
}

/// The host platform directory name (`darwin-arm64`, `linux-x64`, ...).
fn Host_Platform() -> String {
	let Os = match std::env::consts::OS {
		"macos" => "darwin",

		"windows" => "win32",

		Other => Other,
	};

	let Arch = match std::env::consts::ARCH {
		"aarch64" => "arm64",

		"x86_64" => "x64",

		"x86" => "ia32",

		Other => Other,
	};

	format!("{Os}-{Arch}")
}

/// Path patterns a placed package never needs at runtime, with the reason.
pub const Prune:&[(&str, &str)] = &[
	("*.map", "source maps are not runtime code"),

	("*.d.ts", "type declarations are compile-time only"),

	("node_modules/", "the closure places every dependency flat"),

	("obj/", "native build intermediates"),

	("obj.target/", "native build intermediates"),
];

/// Platform directory names a prebuilt package can ship (`prebuilds/<name>`,
/// `bin/<name>`).
pub const Platforms:&[&str] = &[
	"darwin-arm64",
	"darwin-x64",
	"linux-arm",
	"linux-arm64",
	"linux-ia32",
	"linux-ppc64",
	"linux-riscv64",
	"linux-s390x",
	"linux-x64",
	"win32-arm64",
	"win32-ia32",
	"win32-x64",
];

/// What a placed package never needs at runtime: the declared `Prune`
/// patterns plus the prebuild directories of every platform but the host's.
pub fn Exclusions() -> Vec<String> {
	let Host = Host_Platform();

	let mut Patterns:Vec<String> =
		Prune.iter().map(|(Pattern, _)| Pattern.to_string()).collect();

	for Platform in Platforms {
		if *Platform != Host.as_str() {
			Patterns.push(format!("{Platform}/"));
		}
	}

	Patterns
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

		let Directory = R!(Let_Some(
			Roots
				.iter()
				.map(|Root| Root.join(&Name))
				.find(|Directory| Directory.join("package.json").is_file()),
			Directory,
			{
				Missing.push(Name);

				continue;
			}
		));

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

		Resolved.push(Package { Directory, Name });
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

		match crate::Artifact::Fn(std::slice::from_ref(
			&crate::Artifact::Candidate {
				Exclude:Exclusions(),

				Force:true,

				From:R!(Each.Directory |> Lossy),

				Recursive:true,

				To:R!(To |> Lossy),
			},
		)) {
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
