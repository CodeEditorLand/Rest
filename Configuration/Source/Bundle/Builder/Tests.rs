//! # Bundle::Builder::Tests: one builder with the default bundle options and the given output directory

use std::path::Path;

use super::BundleBuilder;
use crate::Configuration;

/// One builder with the default bundle options and the given output directory.
fn Builder(OutputDir: &str) -> BundleBuilder {
	BundleBuilder::Fn(Configuration::Stage::Bundle::StageBundleRow {
		OutputDir: OutputDir.to_string(),

		..Default::default()
	})
}

/// Only the trailing TypeScript suffix becomes `.js`; a `.ts` earlier in the
/// file name is part of the name and survives.
#[test]
fn destination_maps_only_the_trailing_typescript_suffix() {
	let Builder = Builder("out");

	for (Source, Expected) in [
		("dir/foo.ts.helper.ts", "out/foo.ts.helper.js"),
		("dir/view.tsx", "out/view.js"),
		("dir/module.mts", "out/module.js"),
		("dir/legacy.cts", "out/legacy.js"),
		("dir/plain.js", "out/plain.js"),
		("dir/notes.ts.txt", "out/notes.ts.txt"),
	] {
		assert_eq!(
			Builder.Destination(Path::new(Source)),
			Path::new(Expected).to_path_buf(),
			"destination of {Source}"
		);
	}
}

/// The module graph is read from the AST: a multi-line import, a side-effect
/// import with single quotes, a re-export, a star re-export, a literal dynamic
/// import and a literal `require` are all recorded in source order.
#[test]
fn collect_reads_specifiers_from_the_parsed_ast() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Source = Directory.path().join("entry.ts");

	std::fs::write(
		&Source,

		"import {\n\tA,\n\tB,\n} from \"./multi\";\nimport './side-effect';\nexport { C } from './reexport';\nexport * from './star';\nconst Lazy = import('./lazy');\nconst Pkg = require('pkg');\n",
	)
	.expect("write entry");

	let mut Builder = Builder("out");

	Builder.Collect(&Source).expect("collect");

	assert_eq!(
		Builder
			.Graph()
			.get(&Source.to_string_lossy().to_string())
			.expect("entry in the module graph"),
		&vec![
			"./multi".to_string(),
			"./side-effect".to_string(),
			"./reexport".to_string(),
			"./star".to_string(),
			"./lazy".to_string(),
			"pkg".to_string(),
		],
		"specifiers collected from the AST"
	);
}
