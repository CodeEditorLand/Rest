//! # Test::Match::Matchers::ExtensionPoints::ExtensionPointsCollectorIsTheGenericMatcher: the generic matcher reports an extension point under `ExtensionPoints`

/// The generic matcher reports an extension point under `ExtensionPoints`.
#[test]
pub fn Fn() {
	let Source = "registry.registerExtensionPoint({ extensionPoint: \
	              'configuration', jsonSchema: {} });";

	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		Source,
		SourceType::ts(),
	);

	assert!(Parsed.diagnostics.is_empty(), "fixture must parse");

	let Kinds = LibraryRest::Fact::Analysis::Kinds::Defaults::Fn();

	let Hits: Vec<_> = Match::Entry::From::Fn(Source, &Parsed.program, &Kinds)
		.into_iter()
		.filter(|Each| Each.ID == "ExtensionPoints")
		.collect();

	assert_eq!(Hits.len(), 1, "one extension point hit");

	assert_eq!(Hits[0].Key, "configuration");
}

use LibraryRest::Fact::{Analysis::Match, Declaration::Commands};
use oxc_allocator::Allocator;
use oxc_span::SourceType;
