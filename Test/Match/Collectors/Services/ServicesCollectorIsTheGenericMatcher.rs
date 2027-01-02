//! # Test::Match::Collectors::Services::ServicesCollectorIsTheGenericMatcher: the `Services` collector reads the service id, symbol and referenced names

/// The `Services` collector reads the service id, symbol and referenced names.
#[test]
pub fn Fn() {
	let Source =
		"const IFileService = createDecorator<IFileService>('fileService');";

	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		Source,
		SourceType::ts(),
	);

	assert!(Parsed.diagnostics.is_empty(), "fixture must parse");

	let (Rows, Names) = LibraryRest::Fact::Declaration::Services::From::Fn(
		Source,
		&Parsed.program,
	);

	assert_eq!(Rows.len(), 1, "one service row");

	assert_eq!(Rows[0].ID, "fileService");

	assert_eq!(Rows[0].Symbol, "IFileService");

	assert!(Names.contains("IFileService"), "referenced names survive");
}

use LibraryRest::Fact::{Analysis::Match, Declaration::Commands};
use oxc_allocator::Allocator;
use oxc_span::SourceType;
