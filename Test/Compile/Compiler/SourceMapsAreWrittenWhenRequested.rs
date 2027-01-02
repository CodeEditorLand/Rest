//! # Test::Compile::Compiler::SourceMapsAreWrittenWhenRequested: `Compiler::Struct` with `SourceMap` true writes the map beside the module and appends the `sourceMappingURL` comment

/// `Compiler::Struct` with `SourceMap` true writes the map beside the module
/// and appends the `sourceMappingURL` comment.
#[test]
pub fn Fn() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Source = Directory.path().join("sample.ts");

	let Output = Directory.path().join("out/sample.js");

	std::fs::write(&Source, "export const Answer = 42;\n").expect("write");

	let Compiler = Compiler::RestCompiler::Fn(
		Configuration::Request::Compiler::RequestCompilerRow {
			SourceMap: true,

			..Configuration::Request::Compiler::RequestCompilerRow::default()
		},
	);

	let Text = std::fs::read_to_string(&Source).expect("read");

	Compiler
		.Compile(Source.to_str().expect("path"), Text, &Output)
		.expect("compile");

	let Produced = std::fs::read_to_string(&Output).expect("output");

	assert!(
		Produced.contains("//# sourceMappingURL=sample.js.map"),
		"the comment points at the map: {Produced}"
	);

	let Map = std::fs::read_to_string(format!("{}.map", Output.display()))
		.expect("the map is written beside the module");

	assert!(Map.contains("\"mappings\""), "the map carries mappings");

	let Parsed: serde_json::Value =
		serde_json::from_str(&Map).expect("the map is JSON");

	let SourcePath = Parsed["sources"][0].as_str().unwrap_or("");

	assert!(
		SourcePath.ends_with("out/sample.js.map") && !SourcePath.contains('\\'),
		"the map's source path uses `/` separators: {SourcePath}"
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
