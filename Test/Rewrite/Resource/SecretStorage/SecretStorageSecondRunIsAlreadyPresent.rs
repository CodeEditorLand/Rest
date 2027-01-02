//! # Test::Rewrite::Resource::SecretStorage::SecretStorageSecondRunIsAlreadyPresent: a second run on the rewritten text reports `AlreadyPresent`

/// A second run on the rewritten text reports `AlreadyPresent`.
#[test]
pub fn Fn() {
	let Text = concat!(
		"create(body, {\n",
		"\tsecretStorageProvider: new LocalStorageSecretStorageProvider(crypto)\n",
		"});\n",
	);

	let First = Rewrite::Resource::SecretStorage::Fn(
		Text,
		"vs/code/browser/workbench/workbench.js",
	)
	.expect("the first rewrite should succeed");

	let First = match First {
		Rewrite::Contract::Outcome::ContractOutcomeEnumType::Rewritten(
			Each,
		) => Each,

		_ => panic!("expected a rewrite"),
	};

	match Rewrite::Resource::SecretStorage::Fn(
		&First,
		"vs/code/browser/workbench/workbench.js",
	)
	.expect("the second run should succeed")
	{
		Rewrite::Contract::Outcome::ContractOutcomeEnumType::AlreadyPresent => {
		},

		_ => panic!("expected AlreadyPresent"),
	}
}

use LibraryRest::Rewrite;
