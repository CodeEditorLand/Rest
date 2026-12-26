//! # Test::Modules: node_modules closure resolution for placement
//!
//! ## Contract
//!
//! - `Modules::ResolveFrom::Fn(<Parent>, <Name>)` resolves a dependency from
//!   the requiring package's real directory: a nested
//!   `<Parent>/node_modules/<Name>` wins, and when an ancestor is itself a
//!   `node_modules` directory (pnpm's virtual store) its sibling `<Name>` is
//!   found; an unresolvable name yields `None`.
//! - `Modules::Place::Fn(<Names>, <Destination>, <Aliases>)` follows a
//!   transitive dependency through a pnpm-style virtual store: the top-level
//!   `node_modules/<name>` is a directory link into
//!   `node_modules/.pnpm/<name>@<version>/node_modules/<name>` while the
//!   dependency exists only as a sibling beside that real directory, never in
//!   the workspace `node_modules` root; both packages are placed into
//!   `Destination`. A host-compatible optional dependency is placed, an
//!   optional dependency whose `os` rejects this host is skipped, and an absent
//!   optional dependency is skipped silently without failing.
//! - `MUST NOT` share a fixture directory: each test owns and clears
//!   `CARGO_TARGET_TMPDIR/Modules/<Name>` (mechanism: `Fixture`).
//!
//! ## Limits
//!
//! - The directory link is a junction on Windows and a symlink on Unix; the
//!   test asserts the link was created.
//! - Does not exercise aliases or optional dependencies.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

/// A fixture directory this test owns, empty on entry.
fn Fixture(Name:&str) -> PathBuf {
	let Path =
		Path::new(env!("CARGO_TARGET_TMPDIR")).join("Modules").join(Name);

	let _ = std::fs::remove_dir_all(&Path);

	std::fs::create_dir_all(&Path).expect("the fixture root is creatable");

	Path
}

/// Writes a minimal package manifest with the given runtime dependencies.
fn Package(
	Directory:&Path,
	Name:&str,
	Version:&str,
	Dependencies:&[(&str, &str)],
) {
	std::fs::create_dir_all(Directory).expect("the package dir is creatable");

	let Deps:Vec<String> = Dependencies
		.iter()
		.map(|(Dep, Range)| format!("\"{Dep}\": \"{Range}\""))
		.collect();

	let Manifest = format!(
		"{{\"name\": \"{Name}\", \"version\": \"{Version}\", \"dependencies\": {{{}}}}}",
		Deps.join(", ")
	);

	std::fs::write(Directory.join("package.json"), Manifest)
		.expect("the manifest is written");
}

/// Writes a minimal package manifest with runtime dependencies, optional
/// dependencies and an optional `os` constraint.
fn PackageOptional(
	Directory:&Path,
	Name:&str,
	Version:&str,
	Dependencies:&[(&str, &str)],
	Optional:&[(&str, &str)],
	Os:Option<&str>,
) {
	std::fs::create_dir_all(Directory).expect("the package dir is creatable");

	let Pairs = |List:&[(&str, &str)]| -> String {
		List.iter()
			.map(|(Dep, Range)| format!("\"{Dep}\": \"{Range}\""))
			.collect::<Vec<_>>()
			.join(", ")
	};

	let OsField = match Os {
		Some(Os) => format!(", \"os\": [\"{Os}\"]"),

		None => String::new(),
	};

	let Manifest = format!(
		"{{\"name\": \"{Name}\", \"version\": \"{Version}\", \"dependencies\": {{{}}}, \"optionalDependencies\": {{{}}}{OsField}}}",
		Pairs(Dependencies),
		Pairs(Optional)
	);

	std::fs::write(Directory.join("package.json"), Manifest)
		.expect("the manifest is written");
}

/// Links a directory: a junction on Windows (no elevation needed), a symlink
/// elsewhere.
fn Link(Directory:&Path, Target:&Path) {
	#[cfg(windows)]
	{
		let Status = std::process::Command::new("cmd")
			.args(["/C", "mklink", "/J"])
			.arg(Directory)
			.arg(Target)
			.stdout(std::process::Stdio::null())
			.stderr(std::process::Stdio::null())
			.status()
			.expect("mklink /J runs");

		assert!(
			Status.success(),
			"the junction {} -> {} is created",
			Directory.display(),
			Target.display()
		);
	}

	#[cfg(not(windows))]
	{
		std::os::unix::fs::symlink(Target, Directory)
			.expect("the symlink is created");
	}
}

/// Restores the process working directory when the test ends or unwinds.
struct WorkingDirectory(PathBuf);

impl Drop for WorkingDirectory {
	fn drop(&mut self) { let _ = std::env::set_current_dir(&self.0); }
}

/// The resolver walks the requiring package's real directory, including the
/// virtual-store sibling pnpm places beside it.
#[test]
fn ResolvesNestedAndVirtualStoreSiblings() {
	let Root = Fixture("ResolveFrom");

	let Store = Root.join("store/a@1/node_modules");

	let A = Store.join("a");

	let B = Store.join("b");

	let Nested = Root.join("nested/node_modules/c");

	Package(&A, "a", "1.0.0", &[("b", "1.0.0")]);

	Package(&B, "b", "1.0.0", &[]);

	Package(&Nested, "c", "1.0.0", &[]);

	assert_eq!(
		Modules::ResolveFrom::Fn(&A, "b"),
		Some(B.clone()),
		"a virtual-store sibling resolves from the real package directory"
	);

	assert_eq!(
		Modules::ResolveFrom::Fn(&Root.join("nested"), "c"),
		Some(Nested.clone()),
		"a nested node_modules dependency resolves"
	);

	assert_eq!(
		Modules::ResolveFrom::Fn(&A, "absent"),
		None,
		"an unresolvable dependency yields None"
	);
}

/// A transitive dependency that only exists in the virtual store beside its
/// requiring package is placed, not reported missing.
#[test]
fn PlacesTransitiveDependencyFromVirtualStore() {
	let Root = Fixture("Place");

	let Work = Root.join("work");

	let VirtualStore = Work.join("node_modules/.pnpm");

	let AReal = VirtualStore.join("a@1.0.0/node_modules/a");

	let BReal = VirtualStore.join("a@1.0.0/node_modules/b");

	PackageOptional(
		&AReal,
		"a",
		"1.0.0",
		&[("b", "1.0.0")],
		&[
			("opt-host", "1.0.0"),
			("opt-other", "1.0.0"),
			("opt-absent", "1.0.0"),
		],

		None,
	);

	Package(&BReal, "b", "1.0.0", &[]);

	// Present beside the real package and compatible with every host.
	PackageOptional(
		&VirtualStore.join("a@1.0.0/node_modules/opt-host"),

		"opt-host",

		"1.0.0",

		&[],

		&[],

		None,
	);

	// Present beside the real package but built for another platform.
	PackageOptional(
		&VirtualStore.join("a@1.0.0/node_modules/opt-other"),

		"opt-other",

		"1.0.0",

		&[],

		&[],

		Some("not-a-real-os"),
	);

	// `opt-absent` is intentionally not created.

	// The top-level `node_modules/a` is the pnpm link into the virtual store;
	// `b` is NOT present at `work/node_modules/b`.
	Link(&Work.join("node_modules/a"), &AReal);

	assert!(
		!Work.join("node_modules/b").exists(),

		"the fixture keeps b out of the workspace node_modules root"
	);

	let Destination = Root.join("destination");

	let _Guard = WorkingDirectory(std::env::current_dir().expect("cwd"));

	std::env::set_current_dir(&Work).expect("cwd switches to the fixture");

	Modules::Place::Fn(&["a".to_string()], &Destination, &[])
		.expect("placement succeeds");

	drop(_Guard);

	assert!(
		Destination.join("a/package.json").is_file(),

		"the direct dependency is placed"
	);

	assert!(
		Destination.join("b/package.json").is_file(),

		"the transitive virtual-store dependency is placed"
	);

	let PlacedB = std::fs::read_to_string(Destination.join("b/package.json"))
		.expect("the transitive manifest is readable");

	assert!(
		PlacedB.contains("\"name\": \"b\""),

		"the placed manifest belongs to b"
	);

	assert!(
		Destination.join("opt-host/package.json").is_file(),

		"a host-compatible optional dependency is placed"
	);

	assert!(
		!Destination.join("opt-other").exists(),

		"an optional dependency for another platform is skipped"
	);

	assert!(
		!Destination.join("opt-absent").exists(),

		"an absent optional dependency is skipped silently"
	);
}

use std::path::{Path, PathBuf};

use LibraryRest::Modules;
