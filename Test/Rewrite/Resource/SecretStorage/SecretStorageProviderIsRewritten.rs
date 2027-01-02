//! # Test::Rewrite::Resource::SecretStorage::SecretStorageProviderIsRewritten: the browser workbench construction option is replaced with the route-installed native secret provider global and the marker is prepended

/// The browser workbench construction option is replaced with the
/// route-installed native secret provider global and the marker is prepended.
#[test]
pub fn Fn() {
	let Text = concat!(
		"create(mainWindow.document.body, {\n",
		"\t...config,\n",
		"\tsecretStorageProvider: config.remoteAuthority && !secretStorageKeyPath ? undefined : new LocalStorageSecretStorageProvider(secretStorageCrypto)\n",
		"});\n",
	);

	let Outcome = Rewrite::Resource::SecretStorage::Fn(
		Text,
		"vs/code/browser/workbench/workbench.js",
	)
	.expect("the workbench construction option should be rewritten");

	match Outcome {
		Rewrite::Contract::Outcome::ContractOutcomeEnumType::Rewritten(
			Each,
		) => {
			assert!(
				Each.contains("__LAND_SECRET_STORAGE_PROVIDER_REWRITTEN__")
			);

			assert!(Each.contains(
				"secretStorageProvider: globalThis.__LAND_SECRET_STORAGE_PROVIDER__"
			));

			assert!(!Each.contains("new LocalStorageSecretStorageProvider"));
		},

		_ => panic!("expected a rewrite"),
	}
}

use LibraryRest::Rewrite;
