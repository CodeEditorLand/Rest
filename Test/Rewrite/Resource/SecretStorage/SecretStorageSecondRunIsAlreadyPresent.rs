/// A second run on the rewritten text reports `AlreadyPresent`.
#[test]
pub fn Fn() {
	let Text = concat!(
		"create(body, {\n",
		"\tsecretStorageProvider: new LocalStorageSecretStorageProvider(crypto)\n",
		"});\n",
	);

	let First = match Rewrite::Resource::SecretStorage::Fn(Text, "vs/code/browser/workbench/workbench.js") {
		Rewrite::Contract::Outcome::ContractOutcomeEnumType::Rewritten(Each) => Each,

		Other => Compositional::Panicked!("expected a rewrite, got {:?}", Other),
	};

	match Rewrite::Resource::SecretStorage::Fn(&First, "vs/code/browser/workbench/workbench.js") {
		Rewrite::Contract::Outcome::ContractOutcomeEnumType::AlreadyPresent => {},

		Other => Compositional::Panicked!("expected AlreadyPresent, got {:?}", Other),
	}
}

use LibraryRest::Rewrite;
