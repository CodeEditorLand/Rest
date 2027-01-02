//! # Test::Match::Matchers::Match::GenericMatcherAgreesWithTheCommandsCollector: the generic matcher and the `Commands` collector find the same command key

/// The generic matcher and the `Commands` collector find the same command key.
#[test]
pub fn Fn() {
	let Source = "registerCommand('workbench.action.foo', () => {});";

	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		Source,
		SourceType::ts(),
	);

	assert!(Parsed.diagnostics.is_empty(), "fixture must parse");

	let Kinds = LibraryRest::Fact::Analysis::Kinds::Defaults::Fn();

	let Hits = Match::Entry::From::Fn(Source, &Parsed.program, &Kinds);

	let Generic: Vec<_> =
		Hits.iter().filter(|Each| Each.ID == "Commands").collect();

	assert_eq!(Generic.len(), 1, "one command hit");

	assert_eq!(Generic[0].Key, "workbench.action.foo");

	let Rows = Commands::From::Fn(Source, &Parsed.program);

	assert_eq!(Rows.len(), 1, "one command row");

	assert_eq!(
		Rows[0].ID, Generic[0].Key,
		"the matcher and the collector agree"
	);
}

use LibraryRest::Fact::{Analysis::Match, Declaration::Commands};
use oxc_allocator::Allocator;
use oxc_span::SourceType;
