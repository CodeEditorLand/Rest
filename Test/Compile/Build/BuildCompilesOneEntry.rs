//! # Test::Compile::Build::BuildCompilesOneEntry: `Build::Fn` compiles one entry into the requested output directory and reports one built file

/// `Build::Fn` compiles one entry into the requested output directory and
/// reports one built file.
#[tokio::test]
pub async fn Fn() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Source = Directory.path().join("sample.ts");

	std::fs::write(&Source, "export const Answer = 42;\n").expect("write");

	let Output = Directory.path().join("out");

	assert_eq!(
		Build::Fn(
			Source.to_str().expect("path"),
			Some(Output.to_str().expect("output")),
		)
		.await
		.expect("build")
		.into_iter()
		.count(),
		1
	);

	let Emitted = Output.join("sample.js");

	assert!(
		Emitted.is_file(),
		"the walk build wrote no module at {}",
		Emitted.display()
	);

	let Text = std::fs::read_to_string(&Emitted).expect("output");

	assert!(Text.contains("Answer"), "unexpected output: {Text}");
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
