//! # Test::Compile::Compiler::SourceMapsAreAbsentByDefault: with `SourceMap` default false, no map is written and no `sourceMappingURL` comment appears

/// With `SourceMap` default false, no map is written and no
/// `sourceMappingURL` comment appears.
#[test]
pub fn Fn() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Source = Directory.path().join("sample.ts");

	let Output = Directory.path().join("out/sample.js");

	std::fs::write(&Source, "export const Answer = 42;\n").expect("write");

	let Compiler = Compiler::RestCompiler::Fn(
		Configuration::Request::Compiler::RequestCompilerRow::default(),
	);

	let Text = std::fs::read_to_string(&Source).expect("read");

	Compiler
		.Compile(Source.to_str().expect("path"), Text, &Output)
		.expect("compile");

	assert!(
		!std::fs::read_to_string(&Output)
			.expect("output")
			.contains("sourceMappingURL")
	);

	assert!(
		!std::path::Path::new(&format!("{}.map", Output.display())).exists(),
		"no map is written when the switch is off"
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
