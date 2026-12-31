/// The browser workbench construction option is replaced with the route-installed
/// native secret provider global and the marker is prepended.
#[test]
pub fn Fn() {
	let Text = concat!(
		"create(mainWindow.document.body, {\n",
		"\t...config,\n",
		"\tsecretStorageProvider: config.remoteAuthority && !secretStorageKeyPath ? undefined : new LocalStorageSecretStorageProvider(secretStorageCrypto)\n",
		"});\n",
	);

	match Rewrite::Resource::SecretStorage::Fn(Text, "vs/code/browser/workbench/workbench.js") {
		Rewrite::Contract::Outcome::ContractOutcomeEnumType::Rewritten(Each) => {
			assert!(Each.contains("__LAND_SECRET_STORAGE_PROVIDER_REWRITTEN__"));

			assert!(Each.contains(
				"secretStorageProvider: globalThis.__LAND_SECRET_STORAGE_PROVIDER__"
			));

			assert!(!Each.contains("new LocalStorageSecretStorageProvider"));
		},

		Other => {
			Compositional::Panicked!("expected a rewrite, got {:?}", Other);
		}
	}
}

use LibraryRest::Rewrite;
