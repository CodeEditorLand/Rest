//! # Test::Rewrite::Resource::SecretStorage::SecretStorageAbsentWhenNoOption: a workbench module without the construction option is left alone (`Absent`), so a VS Code version without embedder secret storage does not fail the build

/// A workbench module without the construction option is left alone (`Absent`),
/// so a VS Code version without embedder secret storage does not fail the
/// build.
#[test]
pub fn Fn() {
	let Outcome = Rewrite::Resource::SecretStorage::Fn(
		"create(body, { ...config });\n",
		"vs/code/browser/workbench/workbench.js",
	)
	.expect("the module has no secret storage option to refuse");

	match Outcome {
		Rewrite::Contract::Outcome::ContractOutcomeEnumType::Absent => {},

		_ => panic!("expected Absent"),
	}
}

use LibraryRest::Rewrite;
