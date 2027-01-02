//! # Test::TauriConfig::TauriConfigTableIsWritten: writing the reflected rows publishes a non-empty typed store table

/// Writing the reflected rows publishes a non-empty typed store table.
#[test]
pub fn Fn() {
	let Path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../Mountain/tauri.conf.json");

	let Rows = TauriConfig::Fn(&Path).expect("the Tauri config is reflected");

	let Dir = tempfile::tempdir().expect("a temporary store directory");

	let Store = Dir.path().join("Knowledge.redb");

	assert_eq!(
		TauriConfig::Write::Fn(&Store, &Rows).expect("the table is written"),
		Rows.len()
	);

	let Parsed = Store::Upstream::TauriConfig::Read(&Store)
		.expect("the typed table is readable");

	assert_eq!(Parsed.len(), Rows.len());

	assert!(
		Parsed
			.iter()
			.any(|Each| Each.Key == Rows[0].Key && Each.Value == Rows[0].Value),
		"the typed rows keep the reflected key/value pairs"
	);
}

use std::path::PathBuf;

use LibraryRest::Fact::Upstream::TauriConfig;
