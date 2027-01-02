//! # Test::Compile::Compiler::CommentsFollowTheCompilerOption: the default compiler strips comments and `Comments: true` keeps them

/// The default compiler strips comments and `Comments: true` keeps them.
#[test]
pub fn Fn() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Source = Directory.path().join("sample.ts");

	let Output = Directory.path().join("out/sample.js");

	std::fs::write(&Source, "// keep me\nexport const Answer = 42;\n")
		.expect("write");

	let Text = std::fs::read_to_string(&Source).expect("read");

	Compiler::RestCompiler::Fn(
		Configuration::Request::Compiler::RequestCompilerRow::default(),
	)
	.Compile(Source.to_str().expect("path"), Text.clone(), &Output)
	.expect("compile");

	let Without = std::fs::read_to_string(&Output).expect("output");

	assert!(
		!Without.contains("keep me"),
		"the default keeps the comment-free bytes: {Without}"
	);

	Compiler::RestCompiler::Fn(
		Configuration::Request::Compiler::RequestCompilerRow {
			Comments: true,

			..Configuration::Request::Compiler::RequestCompilerRow::default()
		},
	)
	.Compile(Source.to_str().expect("path"), Text, &Output)
	.expect("compile");

	let With = std::fs::read_to_string(&Output).expect("output");

	assert!(With.contains("keep me"), "Comments keeps the comment: {With}");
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
