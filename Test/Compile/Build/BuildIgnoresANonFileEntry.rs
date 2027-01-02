//! # Test::Compile::Build::BuildIgnoresANonFileEntry: a path that is not a file builds nothing

/// A path that is not a file builds nothing.
#[tokio::test]
pub async fn Fn() {
	let Directory = tempfile::tempdir().expect("temp dir");

	assert!(
		Build::Fn(
			Directory.path().to_str().expect("path"),
			Some(Directory.path().to_str().expect("output")),
		)
		.await
		.expect("build")
		.is_empty()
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
