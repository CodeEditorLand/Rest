/// Writing the reflected rows produces a non-empty JSON table.
#[test]
pub fn Fn() {

	let Path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../Mountain/tauri.conf.json");

	let Rows = TauriConfig::Fn(&Path).expect("the Tauri config is reflected");

	let Dir = tempfile::tempdir().expect("a temporary output directory");

	assert_eq!(
		TauriConfig::Write::Fn(Dir.path(), &Rows)
			.expect("the table is written"),

		Rows.len()
	);

	let Text = std::fs::read_to_string(Dir.path().join("tauriConfig.json"))
		.expect("the generated table is readable");

	assert!(!Text.trim().is_empty(), "the generated JSON is non-empty");

	let Parsed:Vec<Common::TauriConfig::Row::Row> =
		serde_json::from_str(&Text).expect("the generated table is valid JSON");

	assert_eq!(Parsed.len(), Rows.len());
}

use std::path::PathBuf;

use LibraryRest::Fact::Upstream::TauriConfig;
