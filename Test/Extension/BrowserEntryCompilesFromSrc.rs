//! # Test::Extension::BrowserEntryCompilesFromSrc: `Extension::Compile` compiles a declared `browser` entry from its `src/` tree into `out/`

/// `Extension::Compile` compiles a declared `browser` entry from its `src/`
/// tree into `out/`.
#[tokio::test]
pub async fn Fn() {
	let Temp = tempfile::tempdir().expect("tempdir");

	let Target: &'static str =
		Box::leak(Temp.path().to_string_lossy().into_owned().into_boxed_str());

	let Paths = LibraryRest::Layout::RestLayoutRow {
		Dependency: "",

		Extension: "extensions",

		Out: "out",

		Source: "",

		Target,
	};

	let Extension = Path::new(Target).join("extensions").join("demo");

	let Source = Extension.join("src");

	std::fs::create_dir_all(&Source).expect("extension src");

	std::fs::write(
		Extension.join("package.json"),
		r#"{"name":"demo","browser":"./out/web.js"}"#,
	)
	.expect("package.json");

	std::fs::write(Source.join("web.ts"), "export const BrowserEntry = 1;\n")
		.expect("write source");

	LibraryRest::Extension::Compile::Fn(&Paths)
		.await
		.expect("browser entry compiles");

	let Built = Extension.join("out").join("web.js");

	assert!(
		Built.is_file(),
		"browser entry was not written at {}",
		Built.display()
	);

	let Text =
		std::fs::read_to_string(&Built).expect("read built browser entry");

	assert!(
		Text.contains("BrowserEntry"),
		"the browser entry keeps its export"
	);

	assert!(
		!Text.lines().any(|Line| {
			let Line = Line.trim_start();

			Line.starts_with("import ") || Line.starts_with("export ")
		}),
		"the browser entry is CommonJS, not ESM: {Text}"
	);

	assert!(
		Text.contains("exports") || Text.contains("module.exports"),
		"the CommonJS entry assigns exports: {Text}"
	);
}

use std::path::{Path, PathBuf};

use LibraryRest::{
	Artifact::Server::Candidate::Excluded::Fn as Excluded,
	Extension::Catalog,
	Layout,
};
