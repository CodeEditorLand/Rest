//! # Test::Match::Matchers::Menus::MenusCollectorIsTheGenericMatcher: the generic matcher reports a menu item with its `command`, `group` and `when` properties

/// The generic matcher reports a menu item with its `command`, `group` and
/// `when` properties.
#[test]
pub fn Fn() {
	let Source = "MenuRegistry.appendMenuItem(MenuId.EditorContext, { \
	              command: 'my.command', group: '1_modification', when: \
	              'editorHasSelection' });";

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
		.filter(|Each| Each.ID == "Menus")
		.collect();

	assert_eq!(Hits.len(), 1, "one menu hit");

	let Prop = |Name: &str| {
		R!(Hits[0]
			.Props
			.iter()
			.find(|(Each, _)| Each == Name)
			.map(|(_, Value)| Value.clone())
			|> Default)
	};

	assert_eq!(Prop("command"), "my.command");

	assert_eq!(Prop("group"), "1_modification");

	assert_eq!(Prop("when"), "editorHasSelection");
}

use LibraryRest::Fact::{Analysis::Match, Declaration::Commands};
use oxc_allocator::Allocator;
use oxc_span::SourceType;
