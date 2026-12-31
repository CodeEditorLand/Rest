/// A workbench module without the construction option is left alone (`Absent`),
/// so a VS Code version without embedder secret storage does not fail the build.
#[test]
pub fn Fn() {
	match Rewrite::Resource::SecretStorage::Fn(
		"create(body, { ...config });\n",
		"vs/code/browser/workbench/workbench.js",
	) {
		Rewrite::Contract::Outcome::ContractOutcomeEnumType::Absent => {},

		Other => Compositional::Panicked!("expected Absent, got {:?}", Other),
	}
}

use LibraryRest::Rewrite;
