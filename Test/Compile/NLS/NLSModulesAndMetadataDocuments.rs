//! # Test::Compile::NLS::NLSModulesAndMetadataDocuments: `NLS::Extract::Read::Modules` derives module ids, keys and messages in sorted file order and keeps `{ key, comment }` metadata; `Metadata::Document`/`Keys` project it

/// `NLS::Extract::Read::Modules` derives module ids, keys and messages in
/// sorted file order and keeps `{ key, comment }` metadata, and
/// `NLS::Metadata::Document`/`Keys` project that model into the loader shapes.
#[test]
pub fn Fn() {
	let Directory = tempfile::tempdir().expect("temp dir");

	std::fs::write(
		Directory.path().join("a.js"),
		"localize('a', 'First'); localize2({ key: 'b', comment: ['note'] }, \
		 'Second');\n",
	)
	.expect("write a.js");

	std::fs::write(Directory.path().join("b.js"), "localize('a', 'Third');\n")
		.expect("write b.js");

	let Modules = NLS::Extract::Read::Modules::Fn(Directory.path());

	assert_eq!(Modules.len(), 2);

	assert_eq!(Modules[0].ModuleID, "a");

	assert_eq!(
		Modules[0].Keys,
		vec![
			NLS::Extract::Contract::Key::ContractKeyEnum::Name("a".to_string()),
			NLS::Extract::Contract::Key::ContractKeyEnum::Info {
				Key: "b".to_string(),
				Comment: Some(vec!["note".to_string()]),
			},
		]
	);

	assert_eq!(Modules[0].Messages, vec!["First", "Second"]);

	assert_eq!(Modules[1].ModuleID, "b");

	assert_eq!(
		Modules[1].Keys,
		vec![NLS::Extract::Contract::Key::ContractKeyEnum::Name(
			"a".to_string()
		)]
	);

	assert_eq!(Modules[1].Messages, vec!["Third"]);

	assert_eq!(
		NLS::Metadata::Document::Fn(&Modules),
		serde_json::json!({
			"keys": {
				"a": [
					"a",
					{ "key": "b", "comment": ["note"] },
				],
				"b": ["a"],
			},
			"messages": {
				"a": ["First", "Second"],
				"b": ["Third"],
			},
		})
	);

	assert_eq!(
		NLS::Metadata::Keys::Fn(&Modules),
		serde_json::json!([["a", ["a", "b"]], ["b", ["a"]],])
	);
}

use LibraryRest::{
	Build,
	Bundle,
	Compiler,
	Configuration,
	Mangle,
	NLS,
	Worker,
};
