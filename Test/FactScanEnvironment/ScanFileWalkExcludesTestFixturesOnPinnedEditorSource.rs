//! # Test::FactScanEnvironment::ScanFileWalkExcludesTestFixturesOnPinnedEditorSource: the real Editor walk skips test fixtures and keeps product source

/// The real Editor walk skips test fixtures and keeps product source.
#[test]
pub fn Fn() {
	let Root = Upstream();

	assert!(Root.is_dir(), "pinned Editor source exists: {}", Root.display());

	let Found = LibraryRest::Fact::Scan::File::Fn::Fn(&Root);

	let Names: Vec<&str> =
		Found.iter().map(|(_, Relative)| Relative.as_str()).collect();

	assert!(
		Names.contains(&"vs/platform/instantiation/common/instantiation.ts"),
		"known product file is selected: {} candidates",
		Names.len()
	);

	for Relative in Names {
		let Segments: Vec<&str> = Relative.split('/').collect();

		assert!(
			!Segments
				.iter()
				.any(|Each| matches!(*Each, "test" | "tests" | "__tests__")),
			"test directory segment must be skipped: {Relative}"
		);

		let Name = Segments.last().copied().unwrap_or("");

		assert!(
			!Name.ends_with(".test.ts")
				&& !Name.ends_with(".test.tsx")
				&& !Name.ends_with(".test.mts"),
			"test file name must be skipped: {Relative}"
		);
	}
}

use std::path::PathBuf;

use crate::Support::Upstream::Fn as Upstream;
