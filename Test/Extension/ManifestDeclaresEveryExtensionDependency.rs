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
}

use std::path::{Path, PathBuf};

use LibraryRest::Artifact::Server::Candidate::Excluded::Fn as Excluded;
use LibraryRest::Extension::Catalog;
use LibraryRest::Layout;
