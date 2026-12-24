use LibraryRest::Build;
use LibraryRest::Bundle;
use LibraryRest::Compiler;
use LibraryRest::Configuration;
use LibraryRest::Mangle;
use LibraryRest::NLS;
use LibraryRest::Worker;

/// A path that is not a file builds nothing.
#[tokio::test]
pub async fn Fn() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Built = Build::Fn(
		Directory.path().to_str().expect("path"),
		Some(Directory.path().to_str().expect("output")),
	)
	.await
	.expect("build");

	assert!(Built.is_empty());
}
