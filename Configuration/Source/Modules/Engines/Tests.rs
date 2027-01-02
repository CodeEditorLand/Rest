//! # Modules::Engines::Tests: engine declaration tests: node and npm string engines, mismatch warnings and conservative unknown ranges

use super::{Check, Declares};

fn Manifest() -> serde_json::Value {
	serde_json::json!({
		"engines": { "node": ">=20", "npm": ">=10" },
		"name": "sample",
		"version": "1.0.0"
	})
}

#[test]
fn declares_reports_declared_engines() {
	assert!(Declares(&Manifest()));

	assert!(!Declares(&serde_json::json!({ "name": "sample" })));

	assert!(!Declares(&serde_json::json!({
		"engines": { "node": 20 }
	})));
}

#[test]
fn mismatched_engine_produces_a_warning() {
	let Warnings = Check(&Manifest(), Some("18.19.0"), Some("10.2.0"));

	assert_eq!(Warnings.len(), 1);

	assert!(Warnings[0].contains("engines.node"));

	assert!(Warnings[0].contains(">=20"));

	assert!(Warnings[0].contains("18.19.0"));
}

#[test]
fn compatible_engines_produce_no_warning() {
	assert!(Check(&Manifest(), Some("20.11.1"), Some("10.8.0")).is_empty());

	assert!(Check(&Manifest(), Some("22.1.0"), Some("11.0.0")).is_empty());
}

#[test]
fn unknown_host_or_range_produces_no_warning() {
	assert!(Check(&Manifest(), None, None).is_empty());

	assert!(Check(&Manifest(), Some("18.0.0"), None).len() == 1);

	assert!(
		Check(
			&serde_json::json!({ "engines": { "node": "latest" } }),
			Some("18.0.0"),
			None
		)
		.is_empty()
	);
}
