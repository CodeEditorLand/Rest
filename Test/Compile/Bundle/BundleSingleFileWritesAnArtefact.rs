//! # Test::Compile::Bundle::BundleSingleFileWritesAnArtefact: `Bundle::Fn` in single-file mode writes one bundled file

/// `Bundle::Fn` in single-file mode writes one bundled file.
#[test]
pub fn Fn() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Source = Directory.path().join("entry.ts");

	std::fs::write(&Source, "export const A = 1;\n").expect("write");

	let mut Config = Configuration::Stage::Bundle::StageBundleRow::SingleFile();

	Config.OutputDir =
		Directory.path().join("out").to_string_lossy().to_string();

	Config.Entries = vec![Source.to_string_lossy().to_string()];

	let Outcome = Bundle::Fn::Fn(Config).expect("bundle");

	assert_eq!(Outcome.BundledFiles.len(), 1);

	assert!(std::path::Path::new(&Outcome.BundledFiles[0]).exists());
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
