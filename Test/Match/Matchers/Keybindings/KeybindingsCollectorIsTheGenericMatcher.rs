//! # Test::Match::Matchers::Keybindings::KeybindingsCollectorIsTheGenericMatcher: the generic matcher resolves a const keybinding id and keeps its key text

/// The generic matcher resolves a const keybinding id and keeps its key text.
#[test]
pub fn Fn() {
	let Source = "const OPEN = \
	              'workbench.action.open';\nKeybindingsRegistry.\
	              registerKeybindingRule({ id: OPEN, primary: KeyMod.CtrlCmd \
	              | KeyCode.KeyO, when: 'editorFocus' });";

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
		.filter(|Each| Each.ID == "Keybindings")
		.collect();

	assert_eq!(Hits.len(), 1, "one keybinding hit");

	assert_eq!(Hits[0].Key, "workbench.action.open");

	assert!(
		R!(Hits[0]
		.Props
		.iter()
		.find(|(Name, _)| Name == "primary")
		.map(|(_, Value)| Value.clone())
		|> Default)
		.contains("CtrlCmd"),
		"key text survives"
	);
}

use LibraryRest::Fact::{Analysis::Match, Declaration::Commands};
use oxc_allocator::Allocator;
use oxc_span::SourceType;
