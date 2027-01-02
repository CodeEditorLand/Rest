//! # Test::FactScanEnvironment::RecursorPoisonedTree: the recursor over a poisoned scratch tree handles test paths, non-TypeScript files and a syntax-error module while returning product files deterministically

/// The recursor over a poisoned scratch tree: test paths, non-TypeScript
/// files and a syntax-error module are handled - product files are returned,
/// the walk terminates, the order is deterministic, and the parser counts the
/// broken module as skipped instead of crashing.
#[test]
pub fn Fn() {
	let Root = Scratch::Dir::Fn("rest-scan-poison", "tree");

	let Write = |Relative: &str, Text: &str| {
		let At = Root.join(Relative);

		std::fs::create_dir_all(At.parent().expect("parent")).expect("mkdir");

		std::fs::write(&At, Text).expect("write");
	};

	Write("vs/product/a.ts", "export const A = 1;\n");

	Write("vs/product/test/a.test.ts", "export {};\n");

	Write("vs/product/readme.md", "# not ts\n");

	Write("vs/product/broken.ts", "export const = ;\n");

	let First = LibraryRest::Fact::Scan::File::Fn::Fn(&Root);

	let Names: Vec<&str> =
		First.iter().map(|(_, Relative)| Relative.as_str()).collect();

	assert!(
		Names.contains(&"vs/product/a.ts"),
		"the product module is selected: {Names:?}"
	);

	assert!(
		!Names.iter().any(|Relative| Relative.ends_with(".test.ts")),
		"the test module is skipped"
	);

	assert!(
		!Names.iter().any(|Relative| Relative.ends_with(".md")),
		"the non-TypeScript file is skipped"
	);

	assert!(
		Names.contains(&"vs/product/broken.ts"),
		"a syntax-error module is still a candidate (the parser decides)"
	);

	assert_eq!(
		Names,
		LibraryRest::Fact::Scan::File::Fn::Fn(&Root)
			.iter()
			.map(|(_, Relative)| Relative.as_str())
			.collect::<Vec<&str>>(),
		"the walk order is deterministic"
	);

	let Kinds = LibraryRest::Fact::Analysis::Kinds::Defaults::Fn();

	let Enums = bbtree::unsync::BBTreeMap::new();

	let Broken = std::fs::read_to_string(Root.join("vs/product/broken.ts"))
		.expect("the broken module reads");

	let Part = LibraryRest::Fact::Scan::Collect::Fn(
		&Root.join("vs/product/broken.ts"),
		"vs/product/broken.ts",
		Some(&Broken),
		&Kinds,
		&Enums,
	);

	assert_eq!(Part.Skipped, 1, "a syntax-error module is counted skipped");

	assert_eq!(Part.Scanned, 0, "a syntax-error module contributes no facts");

	let Unreadable = LibraryRest::Fact::Scan::Collect::Fn(
		&Root.join("vs/product/absent.ts"),
		"vs/product/absent.ts",
		None,
		&Kinds,
		&Enums,
	);

	assert_eq!(
		Unreadable.Skipped, 1,
		"a missing read is counted skipped, not fatal"
	);

	assert_eq!(Unreadable.Scanned, 0);

	Scratch::Clean::Fn(&Root);
}

use std::path::PathBuf;

use TestSupport::Scratch;

use crate::Support::Upstream::Fn as Upstream;
