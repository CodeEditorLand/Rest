//! # Rewrite::Shapes::Drag::Tests: the unprefixed `app-region` property is read beside the prefixed `-webkit-app-region` spelling, and a stylesheet carrying only the unprefixed property is not skipped

use super::Extract::Fn as Extract;

/// The unprefixed `app-region` property is read beside the prefixed
/// `-webkit-app-region` spelling, and a stylesheet carrying only the
/// unprefixed property is not skipped by the fast pre-check.
#[test]
fn unprefixed_app_region_is_extracted_beside_the_prefixed_spelling() {
	let Directory = tempfile::tempdir().expect("temp dir");

	std::fs::write(
		Directory.path().join("titlebar.css"),
		".titlebar { app-region: drag; }\n.btn { -webkit-app-region: no-drag; }\n",
	)
	.expect("write stylesheet");

	let Found = Extract(Directory.path());

	assert_eq!(Found.Drag, vec![".titlebar".to_string()]);

	assert_eq!(Found.NoDrag, vec![".btn".to_string()]);
}

/// The prefixed spelling still wins its bucket and the unprefixed `no-drag`
/// value lands in the no-drag bucket.
#[test]
fn both_spellings_fill_their_value_buckets() {
	let Directory = tempfile::tempdir().expect("temp dir");

	std::fs::write(
		Directory.path().join("mixed.css"),

		".prefixed { -webkit-app-region: drag; }\n.unprefixed { app-region: no-drag; }\n",
	)
	.expect("write stylesheet");

	let Found = Extract(Directory.path());

	assert_eq!(Found.Drag, vec![".prefixed".to_string()]);

	assert_eq!(Found.NoDrag, vec![".unprefixed".to_string()]);
}
