use LibraryRest::Build;
use LibraryRest::Bundle;
use LibraryRest::Compiler;
use LibraryRest::Configuration;
use LibraryRest::Mangle;
use LibraryRest::NLS;
use LibraryRest::Worker;

/// `Bundle::Fn` in single-file mode writes one bundled file.
#[test]
pub fn Fn() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Source = Directory.path().join("entry.ts");

	std::fs::write(&Source, "export const A = 1;\n").expect("write");

	let mut Config = Configuration::Stage::Bundle::Struct::SingleFile();

	Config.OutputDir =
		Directory.path().join("out").to_string_lossy().to_string();

	Config.Entries = vec![Source.to_string_lossy().to_string()];

	let Outcome = Bundle::Fn::Fn(Config).expect("bundle");

	assert_eq!(Outcome.BundledFiles.len(), 1);

	assert!(std::path::Path::new(&Outcome.BundledFiles[0]).exists());
}
