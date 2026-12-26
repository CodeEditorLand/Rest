//! # Modules::Place: place every package in the closure of Names into Destination

/// Place every package in the closure of `Names` into `Destination`.
pub fn Fn(
	Names:&[String],

	Destination:&Path,

	Aliases:&[(String, String)],
) -> anyhow::Result<()> {
	let Roots = Roots();

	let mut Resolved:Vec<Package> = Vec::new();

	let mut Missing:Vec<String> = Vec::new();

	// Optional dependencies that are absent, platform-incompatible or both are
	// allowed to stay unplaced; they are remembered only to avoid re-resolving
	// the same name for every parent.
	let mut Skipped:Vec<String> = Vec::new();

	// Each queued entry carries the package name, the requiring package's real
	// directory once one is known, and whether the edge is an optional one.
	// pnpm's isolated layout keeps a transitive dependency beside its requiring
	// package inside the virtual store rather than in a workspace
	// `node_modules` root, so children are resolved from the parent first and
	// the workspace roots only as a fallback.
	let mut Queue:Vec<(String, Option<PathBuf>, bool)> =
		Names.iter().map(|Name| (Name.clone(), None, false)).collect();

	// Host tool versions are looked up at most once per placement, and only
	// when a resolved package actually declares an engine constraint.
	let mut Node_Version:Option<Option<String>> = None;

	let mut Npm_Version:Option<Option<String>> = None;

	while let Some((Name, From, Optional)) = Queue.pop() {
		if Resolved.iter().any(|Each| Each.Name == Name)
			|| Missing.contains(&Name)
			|| (Optional && Skipped.contains(&Name))
		{
			continue;
		}

		let Directory =
			From.as_deref()
				.and_then(|Parent| ResolveFrom(Parent, &Name))
				.or_else(|| {
					Roots.iter().map(|Root| Root.join(&Name)).find(
						|Directory| Directory.join("package.json").is_file(),
					)
				});

		let Directory = match Directory {
			Some(Directory) => Directory,

			None => {
				if Optional {
					// An optional dependency is allowed to be absent: pnpm
					// omits the ones that do not apply to this host.
					Skipped.push(Name);
				} else {
					Missing.push(Name);
				}

				continue;
			},
		};

		// Resolve a pnpm link to the virtual store so the package's real
		// siblings are visible when its children are queued.
		let RealDirectory = std::fs::canonicalize(&Directory)
			.unwrap_or_else(|_| Directory.clone());

		let Manifest = std::fs::read_to_string(Directory.join("package.json"))
			.ok()
			.and_then(|Raw| {
				serde_json::from_str::<serde_json::Value>(&Raw).ok()
			});

		if let Some(Parsed) = &Manifest {
			// An optional dependency whose `os`/`cpu`/`libc` constraints reject
			// this host is never loaded here; skip it even if it happens to be
			// installed beside its parent.
			if Optional && !HostCompatible(Parsed) {
				Skipped.push(Name);

				continue;
			}

			// Engine mismatches and missing required peers are warnings, not
			// placement failures: npm reports `EBADENGINE`/peer warnings and
			// still installs the package.
			if Engines::Declares(Parsed) {
				let Node = match Engines::Declares_Node(Parsed) {
					true => {
						Node_Version
							.get_or_insert_with(Engines::Host_Node)
							.clone()
					},

					false => None,
				};

				let Npm = match Engines::Declares_Npm(Parsed) {
					true => {
						Npm_Version
							.get_or_insert_with(Engines::Host_Npm)
							.clone()
					},

					false => None,
				};

				for Warning in
					Engines::Check(Parsed, Node.as_deref(), Npm.as_deref())
				{
					println!("modules\twarn: package {Name} {Warning}");
				}
			}

			for Warning in Peers::Warnings(Parsed, &RealDirectory, &Roots) {
				println!("modules\twarn: package {Name} {Warning}");
			}

			// The package's own runtime dependencies join the closure; its
			// optional dependencies join only when they resolve for this host.
			for (Field, ChildOptional) in
				[("dependencies", false), ("optionalDependencies", true)]
			{
				if let Some(Map) =
					Parsed.get(Field).and_then(|Each| Each.as_object())
				{
					for Child in Map.keys() {
						if !Queue.iter().any(|(Each, ..)| Each == Child) {
							Queue.push((
								Child.clone(),
								Some(RealDirectory.clone()),
								ChildOptional,
							));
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

		match crate::Artifact::Operation::Fn::Fn(std::slice::from_ref(
			&crate::Artifact::Model::Candidate::Struct {
				Exclude:Exclusions(),

				Force:true,

				From:R!(Each.Directory |> Lossy),

				Recursive:true,

				To:R!(To |> Lossy),
			},
		)) {
			crate::Artifact::Model::Outcome::Enum::Published(_)
			| crate::Artifact::Model::Outcome::Enum::Unchanged(_) => {
				Placed += 1;
			},

			crate::Artifact::Model::Outcome::Enum::Missing
			| crate::Artifact::Model::Outcome::Enum::Conflict(_)
			| crate::Artifact::Model::Outcome::Enum::Refused(_) => {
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

/// Whether a package's `os`/`cpu`/`libc` constraints accept the host.
fn HostCompatible(Manifest:&serde_json::Value) -> bool {
	Constraint(Manifest, "os", HostPlatform())
		&& Constraint(Manifest, "cpu", HostArchitecture())
		&& Constraint(Manifest, "libc", HostLibc())
}

/// Node's package constraint rule: a positive list must match at least one
/// entry, and any `!`-prefixed entry that matches rejects the host.
fn Constraint(Manifest:&serde_json::Value, Field:&str, Host:&str) -> bool {
	let Some(List) = Manifest.get(Field).and_then(|Each| Each.as_array())
	else {
		return true;
	};

	let mut Positive = false;

	let mut Matched = false;

	for Each in List.iter().filter_map(|Each| Each.as_str()) {
		if let Some(Excluded) = Each.strip_prefix('!') {
			if Excluded == Host {
				return false;
			}
		} else {
			Positive = true;

			if Each == Host {
				Matched = true;
			}
		}
	}

	!Positive || Matched
}

/// `process.platform` spelling of the host OS.
fn HostPlatform() -> &'static str {
	match std::env::consts::OS {
		"windows" => "win32",

		"macos" => "darwin",

		Other => Other,
	}
}

/// `process.arch` spelling of the host CPU architecture.
fn HostArchitecture() -> &'static str {
	match std::env::consts::ARCH {
		"x86_64" => "x64",

		"aarch64" => "arm64",

		"x86" => "ia32",

		Other => Other,
	}
}

/// The C library an optional native package would link against.
fn HostLibc() -> &'static str {
	if cfg!(target_env = "musl") { "musl" } else { "glibc" }
}

use std::path::{Path, PathBuf};

use super::{
	Engines,
	Exclusions::Fn as Exclusions,
	Package::Struct as Package,
	Peers,
	ResolveFrom::Fn as ResolveFrom,
	Roots::Fn as Roots,
};
