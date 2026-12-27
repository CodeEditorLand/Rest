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

	let Parsed:serde_json::Value =
		serde_json::from_str(&Raw).expect("Rest/package.json parses");

	let Declared = Parsed
		.get("dependencies")
		.and_then(|Each| Each.as_object())
		.expect("Rest/package.json declares dependencies");

	let Missing:Vec<&String> =
		Names.iter().filter(|Name| !Declared.contains_key(*Name)).collect();

	assert!(
		Missing.is_empty(),
		"Rest/package.json is missing {} derived extension dependencies: {:?}",
		Missing.len(),
		Missing
	);

	// Runtime-only placement edges are declarative metadata in Rest's own
	// manifest. Every such edge must also be a declared Rest dependency so the
	// workspace installs it; browser bundling reads this same table.
	if let Some(Runtime) =
		Parsed.get("landRuntimeDependencies").and_then(|Each| Each.as_object())
	{
		for (Name, Range) in Runtime {
			assert!(
				Declared.contains_key(Name),
				"landRuntimeDependencies entry {Name} is not a declared Rest dependency"
			);

			assert!(
				Range.as_str().is_some_and(|Each| !Each.is_empty()),
				"landRuntimeDependencies entry {Name} has no range"
			);
		}
	}

	// pnpm's `packageExtensions` is install-time metadata mirroring the same
	// runtime-only edges; when it declares the telemetry extension's
	// undeclared dependency, the placement table must carry that edge too.
	let Workspace = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../pnpm-workspace.yaml");

	if let Ok(Text) = std::fs::read_to_string(&Workspace) {
		if Text.contains("packageExtensions:") {
			let Runtime = Parsed
				.get("landRuntimeDependencies")
				.and_then(|Each| Each.as_object());

			assert!(
				Runtime.is_some_and(|Each| {
					Each.contains_key("@microsoft/applicationinsights-common")
				}),
				"pnpm packageExtensions telemetry edge is not mirrored by \
				 landRuntimeDependencies"
			);
		}
	}
}

use std::path::{Path, PathBuf};

use LibraryRest::{
	Artifact::Server::Candidate::Excluded::Fn as Excluded,
	Extension::Catalog,
	Layout,
};
