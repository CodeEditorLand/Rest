//! # Modules::Peers::Tests: peer dependency tests: missing required or optional peers, incompatible versions and resolution from the requiring package

use super::Warnings;

fn Peer(Directory: &std::path::Path, Name: &str, Version: &str) {
	std::fs::create_dir_all(Directory).expect("peer dir");

	std::fs::write(
		Directory.join("package.json"),
		format!("{{\"name\":\"{Name}\",\"version\":\"{Version}\"}}"),
	)
	.expect("peer manifest");
}

fn Manifest() -> serde_json::Value {
	serde_json::json!({
		"name": "sample",
		"peerDependencies": {
			"missing": "^1.0.0",
			"optional-peer": "^1.0.0",
			"react": "^18.0.0"
		},
		"peerDependenciesMeta": {
			"optional-peer": { "optional": true }
		},
		"version": "1.0.0"
	})
}

#[test]
fn missing_required_peer_warns_but_optional_is_silent() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Root = Directory.path().join("node_modules");

	Peer(&Root.join("react"), "react", "18.2.0");

	let Warnings = Warnings(&Manifest(), Directory.path(), &[Root]);

	assert_eq!(Warnings.len(), 1, "{Warnings:?}");

	assert!(Warnings[0].contains("missing@^1.0.0"));

	assert!(Warnings[0].contains("not installed"));
}

#[test]
fn incompatible_peer_version_warns() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Root = Directory.path().join("node_modules");

	Peer(&Root.join("react"), "react", "17.0.2");

	Peer(&Root.join("missing"), "missing", "1.2.0");

	let Warnings = Warnings(&Manifest(), Directory.path(), &[Root]);

	assert_eq!(Warnings.len(), 1, "{Warnings:?}");

	assert!(Warnings[0].contains("react@^18.0.0"));

	assert!(Warnings[0].contains("found 17.0.2"));
}

#[test]
fn peer_resolves_from_requiring_package_first() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Package = Directory.path().join("package");

	let Nested = Package.join("node_modules");

	Peer(&Nested.join("react"), "react", "18.3.1");

	Peer(&Nested.join("missing"), "missing", "1.0.0");

	let Warnings = Warnings(&Manifest(), &Package, &[]);

	assert!(Warnings.is_empty(), "{Warnings:?}");
}

#[test]
fn unparseable_range_or_version_is_silent() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Root = Directory.path().join("node_modules");

	Peer(&Root.join("react"), "react", "not-a-version");

	Peer(&Root.join("missing"), "missing", "1.0.0");

	let Warnings = Warnings(&Manifest(), Directory.path(), &[Root]);

	assert!(Warnings.is_empty(), "{Warnings:?}");
}
