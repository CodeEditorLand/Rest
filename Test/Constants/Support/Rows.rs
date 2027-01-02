//! # Test::Constants::Support::Rows: reflect one pinned upstream file and return its rows

/// Reflect one pinned upstream file and return its rows.
pub fn Fn(Relative: &str) -> Vec<Constants::Row::ConstantsRowRow> {
	let Path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../Dependency/Microsoft/Dependency/Editor/src/vs")
		.join(Relative);

	let Text = std::fs::read_to_string(&Path).unwrap_or_else(|_| {
		panic!("the upstream file is readable: {Relative}")
	});

	let Allocator = oxc_allocator::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		&Text,
		oxc_span::SourceType::ts(),
	);

	assert!(
		Parsed.diagnostics.is_empty(),
		"the upstream file parses: {Relative}"
	);

	let Rows = Constants::Fn(&Text, &Parsed.program, &format!("vs/{Relative}"));

	assert!(!Rows.is_empty(), "the file's constants are reflected: {Relative}");

	for Each in &Rows {
		assert!(!Each.Origin.is_empty(), "every row carries its origin");

		assert_eq!(
			Each.Origin,
			format!("vs/{Relative}#{}", Each.Name),
			"the origin names the declaring file and symbol: {}",
			Each.Origin
		);
	}

	Rows
}

use std::path::PathBuf;

use LibraryRest::Fact::Upstream::Constants;
