//! # Test::Match::Collectors::Mine::TheMinerKeepsOnlyDeclarationShapes: `Mine::From` keeps callees with a string or object argument and drops noise names

/// `Mine::From` keeps callees with a string or object argument and drops noise
/// names.
#[test]
pub fn Fn() {
	let Source = "registerFoo('id'); localize('key', []); add('x'); \
	              registerBar({}); registerBaz(123); registerQux(SomeConst); \
	              _register('x'); tiny('x'); createThing('x');";

	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		Source,
		SourceType::ts(),
	);

	assert!(Parsed.diagnostics.is_empty(), "fixture must parse");

	let Hits =
		LibraryRest::Fact::Analysis::Mine::From::Fn(Source, &Parsed.program);

	let Mut: Vec<&str> = Hits.iter().map(|Each| Each.Motif.as_str()).collect();

	assert!(Mut.contains(&"registerFoo"), "registerFoo is a declaration shape");

	assert!(
		Mut.contains(&"registerBar"),
		"object argument is a declaration shape"
	);

	assert!(Mut.contains(&"createThing"), "createThing is a declaration shape");

	for Noise in
		["localize", "add", "registerBaz", "registerQux", "_register", "tiny"]
	{
		assert!(!Mut.contains(&Noise), "`{Noise}` must be filtered");
	}
}

use LibraryRest::Fact::{Analysis::Match, Declaration::Commands};
use oxc_allocator::Allocator;
use oxc_span::SourceType;
