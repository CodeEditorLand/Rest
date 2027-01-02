//! # Test::Static::AnUnknownKindIsInert: an unknown callee matches no declared kind

/// An unknown callee matches no declared kind.
#[test]
pub fn Fn() {
	let Source = "registerUnknown('x');";

	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		Source,
		SourceType::ts(),
	);

	assert!(
		Match::Entry::From::Fn(Source, &Parsed.program, &Kinds::Defaults::Fn())
			.is_empty(),
		"no declared kind matches an unknown callee"
	);
}

use LibraryRest::Fact::Analysis::{Kinds, Match};
use oxc_allocator::Allocator;
use oxc_span::SourceType;
