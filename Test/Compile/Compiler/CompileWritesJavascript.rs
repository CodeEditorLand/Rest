//! # Test::Compile::Compiler::CompileWritesJavascript: `Compiler::Struct::Compile` writes a `.js` file containing the module's export

/// `Compiler::Struct::Compile` writes a `.js` file containing the module's
/// export.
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

	assert_eq!(
		Compiler
			.Compile(Source.to_str().expect("path"), Text, &Output)
			.expect("compile"),
		Output.to_string_lossy()
	);

	assert!(
		std::fs::read_to_string(&Output).expect("output").contains("Answer")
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
