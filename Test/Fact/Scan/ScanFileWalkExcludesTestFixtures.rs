//! # Test::Fact::Scan::ScanFileWalkExcludesTestFixtures: the candidate-file walk skips test fixtures and keeps product source

/// The candidate-file walk skips test fixtures and keeps product source.
#[test]
pub fn Fn() {
	let Root = Scratch::Dir::Fn("rest-fact-scan-file", "tree");

	let Files = [
		("vs/platform/instantiation/common/instantiation.ts", "product"),
		(
			"vs/platform/instantiation/test/common/instantiationService.test.ts",
			"test-dir",
		),
		("vs/workbench/api/common/extHost.test.ts", "test-name"),
		("vs/base/common/tests/helper.ts", "tests-dir"),
		("vs/base/common/__tests__/helper.ts", "dunder-tests"),
	];

	for (Relative, _) in Files {
		let At = Root.join(Relative);

		std::fs::create_dir_all(At.parent().expect("parent")).expect("mkdir");

		std::fs::write(&At, "export {};\n").expect("write");
	}

	let Found = LibraryRest::Fact::Scan::File::Fn::Fn(&Root);

	let Names: Vec<&str> =
		Found.iter().map(|(_, Relative)| Relative.as_str()).collect();

	assert!(
		Names.contains(&"vs/platform/instantiation/common/instantiation.ts"),
		"product source is selected: {Names:?}"
	);

	for (Relative, Kind) in Files {
		if Kind == "product" {
			continue;
		}

		assert!(
			!Names.contains(&Relative),
			"{Kind} path must be skipped: {Relative}"
		);
	}

	Scratch::Clean::Fn(&Root);
}

use TestSupport::Scratch;
