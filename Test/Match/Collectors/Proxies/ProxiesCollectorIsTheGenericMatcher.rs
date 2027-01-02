//! # Test::Match::Collectors::Proxies::ProxiesCollectorIsTheGenericMatcher: the `Proxies` collector reads the proxy id and its type argument

/// The `Proxies` collector reads the proxy id and its type argument.
#[test]
pub fn Fn() {
	let Source = "const MainContext = \
	              createProxyIdentifier<MainContextShape>('MainContext');";

	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		Source,
		SourceType::ts(),
	);

	assert!(Parsed.diagnostics.is_empty(), "fixture must parse");

	let Rows = LibraryRest::Fact::Declaration::Proxies::From::Fn(
		Source,
		&Parsed.program,
	);

	assert_eq!(Rows.len(), 1, "one proxy row");

	assert_eq!(Rows[0].ID, "MainContext");

	assert_eq!(Rows[0].Interface, "MainContextShape", "type argument survives");
}

use LibraryRest::Fact::{Analysis::Match, Declaration::Commands};
use oxc_allocator::Allocator;
use oxc_span::SourceType;
