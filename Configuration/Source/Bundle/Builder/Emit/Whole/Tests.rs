//! # Bundle::Builder::Emit::Whole::Tests: two entries concatenate into one file with one combined map whose sources include both entries' maps

use std::path::Path;

use crate::{
	Bundle::{Builder::BundleBuilder as Builder, Mode},
	Configuration,
};

fn Config(
	Directory: &Path,

	Entries: &[&Path],

	TreeShaking: bool,

	SourceMap: bool,
) -> Configuration::Stage::Bundle::StageBundleRow {
	Configuration::Stage::Bundle::StageBundleRow {
		Mode: Mode::BundleModeEnum::Bundle,

		OutputDir: Directory.join("out").to_string_lossy().to_string(),

		OutputFile: "bundle.js".to_string(),

		SourceMap,

		TreeShaking,

		Entries: Entries
			.iter()
			.map(|Each| Each.to_string_lossy().to_string())
			.collect(),

		..Default::default()
	}
}

/// Two entries concatenate into one file with one combined map whose sources
/// include both entries' maps.
#[test]
fn whole_writes_one_concatenated_source_map() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let A = Directory.path().join("a.ts");

	let B = Directory.path().join("b.ts");

	std::fs::write(&A, "export const A = 1;\n").expect("write a");

	std::fs::write(&B, "export const B = 2;\n").expect("write b");

	let mut Instance =
		Builder::Fn(Config(Directory.path(), &[&A, &B], false, true));

	let Outcome = Instance.Build().expect("whole build");

	let Map_Path = Outcome.SourceMapPath.expect("concatenated map path");

	assert!(Path::new(&Map_Path).is_file(), "map written at {Map_Path}");

	let Map = std::fs::read_to_string(&Map_Path).expect("map readable");

	let Value: serde_json::Value =
		serde_json::from_str(&Map).expect("map json");

	assert_eq!(Value["version"], 3);

	assert_eq!(Value["file"], "bundle.js");

	assert_eq!(
		Value["sources"].as_array().expect("sources array").len(),
		2,
		"both entries contribute a source"
	);

	assert!(
		!Value["mappings"].as_str().expect("mappings").is_empty(),
		"combined map has mappings"
	);

	let Output =
		std::fs::read_to_string(Directory.path().join("out/bundle.js"))
			.expect("bundle readable");

	assert!(Output.contains("export const A = 1;"));

	assert!(Output.contains("export const B = 2;"));

	assert_eq!(
		Output.matches("sourceMappingURL").count(),
		1,
		"exactly one map comment: {Output}"
	);

	assert!(Output.contains("sourceMappingURL=bundle.js.map"));
}

/// With tree shaking on, dropped comment and blank lines are omitted from the
/// output and the concatenated map is still written and referenced once.
#[test]
fn shaken_whole_still_writes_its_map() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let A = Directory.path().join("a.ts");

	let B = Directory.path().join("b.ts");

	std::fs::write(
		&A,
		"// leading comment\nexport const A = 1;\n\nexport const B = 2;\n",
	)
	.expect("write a");

	std::fs::write(&B, "export const C = 3;\n").expect("write b");

	let mut Instance =
		Builder::Fn(Config(Directory.path(), &[&A, &B], true, true));

	let Outcome = Instance.Build().expect("shaken build");

	let Map_Path = Outcome.SourceMapPath.expect("concatenated map path");

	assert!(Path::new(&Map_Path).is_file(), "map written at {Map_Path}");

	let Output =
		std::fs::read_to_string(Directory.path().join("out/bundle.js"))
			.expect("bundle readable");

	assert!(!Output.contains("leading comment"));

	assert!(Output.contains("export const A = 1;"));

	assert!(Output.contains("export const B = 2;"));

	assert!(Output.contains("export const C = 3;"));

	assert_eq!(
		Output.matches("sourceMappingURL").count(),
		1,
		"exactly one map comment: {Output}"
	);

	let Value: serde_json::Value = serde_json::from_str(
		&std::fs::read_to_string(&Map_Path).expect("map readable"),
	)
	.expect("map json");

	assert_eq!(Value["version"], 3);

	assert_eq!(Value["sources"].as_array().expect("sources").len(), 2);

	assert!(!Value["mappings"].as_str().expect("mappings").is_empty());
}

/// With source maps off, `Whole` claims no map and appends no comment.
#[test]
fn whole_without_maps_claims_none() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let A = Directory.path().join("a.ts");

	std::fs::write(&A, "export const A = 1;\n").expect("write a");

	let mut Instance =
		Builder::Fn(Config(Directory.path(), &[&A], false, false));

	assert!(Instance.Build().expect("build").SourceMapPath.is_none());

	assert!(!Directory.path().join("out/bundle.js.map").exists());

	assert!(
		!std::fs::read_to_string(Directory.path().join("out/bundle.js"))
			.expect("bundle readable")
			.contains("sourceMappingURL")
	);
}
