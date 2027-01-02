//! # Test::WatchLive::ClassifyMapsEachOwner: each changed path maps to the owner that knows how to rebuild it

/// Each changed path maps to the owner that knows how to rebuild it.
#[test]
pub fn Fn() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Land = Directory.path();

	let Write = |Relative: &str, Text: &str| {
		let At = Land.join(Relative);

		std::fs::create_dir_all(At.parent().expect("parent")).expect("mkdir");

		std::fs::write(&At, Text).expect("write");

		At
	};

	Write(
		"Element/Demo/package.json",
		"{\"name\":\"@codeeditorland/demo\",\"scripts\":{\"prepublishOnly\":\"true\"}}",
	);

	let Source = Write("Element/Demo/Source/a.ts", "export const A = 1;\n");

	let VSCode = Write(
		"Dependency/Microsoft/Dependency/Editor/src/vs/a.ts",
		"export const B = 1;\n",
	);

	let Rewrite_File = Write(
		"Element/Rest/Configuration/Source/Rewrite/Polyfill/X.ts",
		"export {};\n",
	);

	let Rest_File = Write(
		"Element/Rest/Configuration/Source/Compiler/Run.rs",
		"fn main() {}\n",
	);

	let Rust =
		Write("Element/Mountain/Configuration/Source/a.rs", "fn main() {}\n");

	let Ignored = [
		Write("Element/Mountain/Target/generated.rs", "fn main() {}\n"),
		Write("Element/Mountain/node_modules/pkg/a.rs", "fn main() {}\n"),
		Write("Element/Mountain/Documentation/a.rs", "fn main() {}\n"),
		Write(
			"Element/Mountain/Configuration/Generated/Surface/a.rs",
			"fn main() {}\n",
		),
		Write(
			"Element/Mountain/Configuration/Generated/Rest/a.rs",
			"fn main() {}\n",
		),
	];

	let Packages = WatchRoot::Packages::Fn(Land);

	assert_eq!(Packages.len(), 1, "one package with prepublishOnly");

	assert!(
		matches!(
			Pipeline::Owner::Classify::Fn(Land, &Packages, &VSCode),
			Some(Pipeline::Kind::PipelineKindEnum::VSCode(_))
		),
		"Editor src .ts is VSCode"
	);

	assert!(
		matches!(
			Pipeline::Owner::Classify::Fn(Land, &Packages, &Rewrite_File),
			Some(Pipeline::Kind::PipelineKindEnum::Rewrite(_))
		),
		"Rewrite .ts is Rewrite"
	);

	assert!(
		matches!(
			Pipeline::Owner::Classify::Fn(Land, &Packages, &Rest_File),
			Some(Pipeline::Kind::PipelineKindEnum::Rest(_))
		),
		"Rest compiler source is Rest"
	);

	assert!(
		matches!(
			Pipeline::Owner::Classify::Fn(Land, &Packages, &Rust),
			Some(Pipeline::Kind::PipelineKindEnum::Rust)
		),
		"Mountain .rs is Rust"
	);

	for Path in &Ignored {
		assert!(
			Pipeline::Owner::Classify::Fn(Land, &Packages, Path).is_none(),
			"ignored Mountain subtree: {}",
			Path.display()
		);
	}

	assert!(
		matches!(
			Pipeline::Owner::Classify::Fn(Land, &Packages, &Source),

			Some(Pipeline::Kind::PipelineKindEnum::Package(Name)) if Name == "@codeeditorland/demo"
		),
		"package Source is Package"
	);
}

use std::time::Duration;

use clap::Parser;
use LibraryRest::{
	CLI::{
		Parser::Root as CLIRoot,
		Run::Build::Watch::{
			Inject,
			Mount,
			Pipeline,
			Reload,
			Root as WatchRoot,
		},
	},
	Rewrite,
};
