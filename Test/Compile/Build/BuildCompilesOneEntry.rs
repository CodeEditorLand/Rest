use LibraryRest::Build;
use LibraryRest::Bundle;
use LibraryRest::Compiler;
use LibraryRest::Configuration;
use LibraryRest::Mangle;
use LibraryRest::NLS;
use LibraryRest::Worker;

/// `Build::Fn` compiles one entry into the requested output directory and
/// reports one built file.
#[tokio::test]
pub async fn Fn() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Source = Directory.path().join("sample.ts");

	std::fs::write(&Source, "export const Answer = 42;\n").expect("write");

	let Output = Directory.path().join("out");

	let Built = Build::Fn(
		Source.to_str().expect("path"),
		Some(Output.to_str().expect("output")),
	)
	.await
	.expect("build");

	assert_eq!(Built.into_iter().count(), 1);

	let Emitted = Output.join("sample.js");

	assert!(
		Emitted.is_file(),
		"the walk build wrote no module at {}",
		Emitted.display()
	);

	let Text = std::fs::read_to_string(&Emitted).expect("output");

	assert!(Text.contains("Answer"), "unexpected output: {Text}");
}
