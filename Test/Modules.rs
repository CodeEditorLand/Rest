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
fn Fixture(Name: &str) -> PathBuf {
	let Path =
		Path::new(env!("CARGO_TARGET_TMPDIR")).join("Modules").join(Name);

	let _ = std::fs::remove_dir_all(&Path);

	std::fs::create_dir_all(&Path).expect("the fixture root is creatable");

	Path
}

/// Writes a minimal package manifest with the given runtime dependencies.
fn Package(
	Directory: &Path,
	Name: &str,
	Version: &str,
	Dependencies: &[(&str, &str)],
) {
	std::fs::create_dir_all(Directory).expect("the package dir is creatable");

	let Deps: Vec<String> = Dependencies
		.iter()
		.map(|(Dep, Range)| format!("\"{Dep}\": \"{Range}\""))
		.collect();

	std::fs::write(Directory.join("package.json"), format!(
		"{{\"name\": \"{Name}\", \"version\": \"{Version}\", \"dependencies\": {{{}}}}}",
		Deps.join(", ")
	))
		.expect("the manifest is written");
}

/// Writes a minimal package manifest with runtime dependencies, optional
/// dependencies and an optional `os` constraint.
fn PackageOptional(
	Directory: &Path,
	Name: &str,
	Version: &str,
	Dependencies: &[(&str, &str)],
	Optional: &[(&str, &str)],
	OS: Option<&str>,
) {
	std::fs::create_dir_all(Directory).expect("the package dir is creatable");

	let Pairs = |List: &[(&str, &str)]| -> String {
		List.iter()
			.map(|(Dep, Range)| format!("\"{Dep}\": \"{Range}\""))
			.collect::<Vec<_>>()
			.join(", ")
	};

	let OSField = match OS {
		Some(OS) => format!(", \"os\": [\"{OS}\"]"),

		None => String::new(),
	};

	std::fs::write(Directory.join("package.json"), format!(
		"{{\"name\": \"{Name}\", \"version\": \"{Version}\", \"dependencies\": {{{}}}, \"optionalDependencies\": {{{}}}{OSField}}}",
		Pairs(Dependencies),
		Pairs(Optional)
	))
		.expect("the manifest is written");
}

/// Links a directory: a junction on Windows (no elevation needed), a symlink
/// elsewhere.
fn Link(Directory: &Path, Target: &Path) {
	#[cfg(windows)]
	{
		assert!(
			std::process::Command::new("cmd")
				.args(["/C", "mklink", "/J"])
				.arg(Directory)
				.arg(Target)
				.stdout(std::process::Stdio::null())
				.stderr(std::process::Stdio::null())
				.status()
				.expect("mklink /J runs")
				.success(),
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

	Package(&VirtualStore.join("a@1.0.0/node_modules/b"), "b", "1.0.0", &[]);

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

	Modules::Place::Fn(&[Need("a", "*")], &Destination, &[])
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

	assert!(
		std::fs::read_to_string(Destination.join("b/package.json"))
			.expect("the transitive manifest is readable")
			.contains("\"name\": \"b\""),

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

/// One range-bearing requirement for a fixture package.
fn Need(Name: &str, Range: &str) -> Modules::Place::Requirement {

	Modules::Place::Requirement {
		Name: Name.to_string(),

		Range: Range.to_string(),

		Scope: None,
	}
}

/// The version declared by a placed package's manifest.
fn Placed_Version(At: &Path) -> String {

	let Raw = std::fs::read_to_string(At.join("package.json"))
		.expect("the placed manifest is readable");

	for Prefix in ["\"version\": \"", "\"version\":\""] {
		if let Some((_, Rest)) = Raw.split_once(Prefix) {
			if let Some((Version, _)) = Rest.split_once('"') {
				return Version.to_string();
			}
		}
	}

	panic!("the placed manifest has no version: {Raw}");
}

/// A range-aware placement hoists the compatible direct version, keeps the
/// incompatible workspace-root version out of the way, and nests the
/// compatible transitive version under its requiring package.
#[test]
fn PlacesRangeCompatibleVersionsHoistedAndNested() {

	let Root = Fixture("PlaceRanges");

	let Work = Root.join("work");

	let NodeModules = Work.join("node_modules");

	let VirtualStore = NodeModules.join(".pnpm");

	// Workspace-root hoisted version, incompatible with every declared range.
	Package(
		&NodeModules.join("jsonc-parser"),

		"jsonc-parser",

		"4.0.0-next.2",

		&[],
	);

	// Compatible versions exist only in the pnpm virtual store.
	Package(
		&VirtualStore.join("jsonc-parser@2.3.1/node_modules/jsonc-parser"),

		"jsonc-parser",

		"2.3.1",

		&[],
	);

	Package(
		&VirtualStore.join("jsonc-parser@3.3.1/node_modules/jsonc-parser"),

		"jsonc-parser",

		"3.3.1",

		&[],
	);

	// The requiring package resolves its own compatible sibling in the
	// virtual store, while its root link is the hoisted entry.
	let Emmet = VirtualStore
		.join("@vscode+emmet-helper@2.11.0/node_modules/@vscode/emmet-helper");

	Package(
		&Emmet,

		"@vscode/emmet-helper",

		"2.11.0",

		&[("jsonc-parser", "^2.3.0")],
	);

	Package(
		&VirtualStore
			.join("@vscode+emmet-helper@2.11.0/node_modules/jsonc-parser"),

		"jsonc-parser",

		"2.3.1",

		&[],
	);

	std::fs::create_dir_all(NodeModules.join("@vscode"))
		.expect("the scoped root directory is creatable");

	Link(&NodeModules.join("@vscode/emmet-helper"), &Emmet);

	let Staging = Root.join("staging");

	std::fs::create_dir_all(&Staging).expect("the staging root is creatable");

	let Requirements = vec![
		Need("jsonc-parser", "^3.2.0"),

		Need("@vscode/emmet-helper", "^2.8.8"),
	];

	let _Guard = WorkingDirectory(std::env::current_dir().expect("cwd"));

	std::env::set_current_dir(&Work).expect("cwd switches to the fixture");

	Modules::Place::Scoped(&Requirements, &Staging, &[])
		.expect("scoped placement succeeds");

	drop(_Guard);

	let Placed = Staging.join("node_modules");

	assert_eq!(
		Placed_Version(&Placed.join("jsonc-parser")),

		"3.3.1",

		"the top-level compatible version is hoisted over the incompatible root one"
	);

	assert_eq!(Placed_Version(&Placed.join("@vscode/emmet-helper")), "2.11.0");

	assert_eq!(
		Placed_Version(
			&Placed.join("@vscode/emmet-helper/node_modules/jsonc-parser")
		),

		"2.3.1",

		"the requiring package gets the version its declared range accepts"
	);
}

/// A built-in extension whose declared range the hoisted version does not
/// satisfy gets its own compatible copy under the extension directory.
#[test]
fn PlacesScopedConflictUnderTheExtension() {

	let Root = Fixture("PlaceScoped");

	let Work = Root.join("work");

	let NodeModules = Work.join("node_modules");

	Package(&NodeModules.join("scoped-lib"), "scoped-lib", "2.1.0", &[]);

	Package(
		&NodeModules
			.join(".pnpm")
			.join("scoped-lib@1.5.0/node_modules/scoped-lib"),

		"scoped-lib",

		"1.5.0",

		&[],
	);

	let Staging = Root.join("staging");

	std::fs::create_dir_all(&Staging).expect("the staging root is creatable");

	let Requirements = vec![
		Modules::Place::Requirement {
			Name: "scoped-lib".to_string(),

			Range: "^1.0.0".to_string(),

			Scope: Some("ext-a".to_string()),
		},

		Modules::Place::Requirement {
			Name: "scoped-lib".to_string(),

			Range: "^2.0.0".to_string(),

			Scope: Some("ext-b".to_string()),
		},
	];

	let _Guard = WorkingDirectory(std::env::current_dir().expect("cwd"));

	std::env::set_current_dir(&Work).expect("cwd switches to the fixture");

	Modules::Place::Scoped(&Requirements, &Staging, &[])
		.expect("scoped placement succeeds");

	drop(_Guard);

	assert_eq!(
		Placed_Version(&Staging.join("node_modules/scoped-lib")),

		"2.1.0",

		"the hoisted copy serves the extension whose range it satisfies"
	);

	assert_eq!(
		Placed_Version(&Staging.join("ext-a/node_modules/scoped-lib")),

		"1.5.0",

		"the conflicting extension gets its own compatible copy"
	);

	assert!(
		!Staging.join("ext-b/node_modules/scoped-lib").exists(),

		"the extension satisfied by the hoisted copy gets no duplicate"
	);
}

/// A package that loads the extension API (`vscode`) is placed inside every
/// consuming extension, and a package that depends on one is scoped with that
/// dependency nested inside the extension.
#[test]
fn ScopesVSCodeAPIConsumersUnderTheExtension() {

	let Root = Fixture("PlaceVSCodeScope");

	let Work = Root.join("work");

	let NodeModules = Work.join("node_modules");

	let APIUser = NodeModules.join("api-user");

	Package(&APIUser, "api-user", "1.0.0", &[]);

	std::fs::write(
		APIUser.join("index.js"),

		"module.exports = require(\"vscode\");\n",
	)
	.expect("the api consumer is written");

	let Wrapper = NodeModules.join("api-wrapper");

	Package(&Wrapper, "api-wrapper", "1.0.0", &[("api-user", "^1.0.0")]);

	std::fs::write(
		Wrapper.join("index.js"),

		"module.exports = require(\"api-user\");\n",
	)
	.expect("the wrapper is written");

	let Staging = Root.join("staging");

	std::fs::create_dir_all(&Staging).expect("the staging root is creatable");

	let Requirements = vec![
		Modules::Place::Requirement {
			Name: "api-user".to_string(),

			Range: "^1.0.0".to_string(),

			Scope: Some("ext-a".to_string()),
		},

		Modules::Place::Requirement {
			Name: "api-user".to_string(),

			Range: "^1.0.0".to_string(),

			Scope: Some("ext-b".to_string()),
		},

		Modules::Place::Requirement {
			Name: "api-wrapper".to_string(),

			Range: "^1.0.0".to_string(),

			Scope: Some("ext-c".to_string()),
		},
	];

	let _Guard = WorkingDirectory(std::env::current_dir().expect("cwd"));

	std::env::set_current_dir(&Work).expect("cwd switches to the fixture");

	Modules::Place::Scoped(&Requirements, &Staging, &[])
		.expect("scoped placement succeeds");

	drop(_Guard);

	assert!(
		Staging.join("ext-a/node_modules/api-user/index.js").is_file(),

		"a vscode consumer is copied under its first extension"
	);

	assert!(
		Staging.join("ext-b/node_modules/api-user/index.js").is_file(),

		"a vscode consumer is copied under every consuming extension"
	);

	assert!(
		Staging
			.join(
				"ext-c/node_modules/api-wrapper/node_modules/api-user/index.js"
			)
			.is_file(),

		"a transitive vscode consumer is nested inside the extension"
	);
}

/// An exact prerelease pin prefers the pinned suffix over another installed
/// suffix with the same numeric core.
#[test]
fn PrefersExactPrereleasePin() {

	let Root = Fixture("PlaceExactPin");

	let Work = Root.join("work");

	let NodeModules = Work.join("node_modules");

	let VirtualStore = NodeModules.join(".pnpm");

	Package(&NodeModules.join("pinned"), "pinned", "0.0.2-206", &[]);

	Package(
		&VirtualStore.join("pinned@0.0.2-205/node_modules/pinned"),

		"pinned",

		"0.0.2-205",

		&[],
	);

	Package(
		&VirtualStore.join("pinned@0.0.2-206/node_modules/pinned"),

		"pinned",

		"0.0.2-206",

		&[],
	);

	let Staging = Root.join("staging");

	std::fs::create_dir_all(&Staging).expect("the staging root is creatable");

	let Requirements = vec![Need("pinned", "0.0.2-205")];

	let _Guard = WorkingDirectory(std::env::current_dir().expect("cwd"));

	std::env::set_current_dir(&Work).expect("cwd switches to the fixture");

	Modules::Place::Scoped(&Requirements, &Staging, &[])
		.expect("scoped placement succeeds");

	drop(_Guard);

	assert_eq!(
		Placed_Version(&Staging.join("node_modules/pinned")),

		"0.0.2-205"
	);
}

use std::path::{Path, PathBuf};

use LibraryRest::Modules;
