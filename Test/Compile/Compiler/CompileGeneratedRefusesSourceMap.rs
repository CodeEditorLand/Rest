use LibraryRest::Build;
use LibraryRest::Bundle;
use LibraryRest::Compiler;
use LibraryRest::Configuration;
use LibraryRest::Mangle;
use LibraryRest::NLS;
use LibraryRest::Worker;

/// `Generated` refuses a source map because the inserted lines and banner
/// would leave every mapping stale.
#[test]
pub fn Fn() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Source = Directory.path().join("sample.ts");

	let Output = Directory.path().join("out/sample.js");

	std::fs::write(&Source, "export const A = 1;\n").expect("write");

	let mut Config = Configuration::Request::Compiler::Struct::default();

	Config.Generated = true;

	Config.SourceMap = true;

	let Compiler = Compiler::Struct::Fn(Config);

	let Text = std::fs::read_to_string(&Source).expect("read");

	assert!(
		Compiler
			.Compile(Source.to_str().expect("path"), Text, &Output)
			.is_err()
	);
}
