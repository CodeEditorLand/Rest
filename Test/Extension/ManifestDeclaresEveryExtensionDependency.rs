//! # Test::Extension::ManifestDeclaresEveryExtensionDependency: the Rest package manifest declares every runtime package the shipped extensions depend on

/// The Rest package manifest declares every runtime package the shipped
/// extensions depend on.
#[test]
pub fn Fn() {
	let Paths = Layout::Default::Fn::Fn();

	let Outcome = Catalog::Fn::Fn(&Paths);

	let Excluded = Excluded();

	let Names = Catalog::Dependency_Names::Fn(&Outcome.Rows, &Excluded);

	assert!(
		!Names.is_empty(),
		"the derived dependency set is empty - the catalogue read no manifests"
	);

	let Manifest =
		PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("package.json");

	let Raw = std::fs::read_to_string(&Manifest)
		.expect("Rest/package.json is readable");

	let Parsed: serde_json::Value =
		serde_json::from_str(&Raw).expect("Rest/package.json parses");

	let Declared = Parsed
		.get("dependencies")
		.and_then(|Each| Each.as_object())
		.expect("Rest/package.json declares dependencies");

	let Missing: Vec<&String> =
		Names.iter().filter(|Name| !Declared.contains_key(*Name)).collect();

	assert!(
		Missing.is_empty(),
		"Rest/package.json is missing {} derived extension dependencies: {:?}",
		Missing.len(),
		Missing
	);

	// Runtime-only placement edges are derived from pnpm's `packageExtensions`
	// in `pnpm-workspace.yaml` (one source of truth shared with install and
	// browser bundling). Every derived edge must also be a declared Rest
	// dependency so the workspace installs it.
	let Runtime = LibraryRest::Extension::Packages::Runtime_Dependencies();

	if PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../pnpm-workspace.yaml")
		.is_file()
	{
		assert!(
			!Runtime.is_empty(),
			"pnpm-workspace.yaml packageExtensions runtime edges were not derived"
		);
	}

	for (Name, Range) in &Runtime {
		assert!(
			Declared.contains_key(Name),
			"packageExtensions runtime edge {Name} is not a declared Rest dependency"
		);

		assert!(
			!Range.is_empty(),
			"packageExtensions runtime edge {Name} has no range"
		);
	}
}

use std::path::PathBuf;

use LibraryRest::{
	Artifact::Server::Candidate::Excluded::Fn as Excluded,
	Extension::Catalog,
	Layout,
};
