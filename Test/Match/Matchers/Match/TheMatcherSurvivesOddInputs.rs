//! # Test::Match::Matchers::Match::TheMatcherSurvivesOddInputs: malformed, template, numeric and unicode arguments yield no hit with an empty key; a literal and a unicode command still match

/// Malformed, template, numeric and unicode arguments yield no hit with an
/// empty key; a literal and a unicode command still match.
#[test]
pub fn Fn() {
	let Kinds = LibraryRest::Fact::Analysis::Kinds::Defaults::Fn();

	for Source in [
		"registerCommand();",
		"registerCommand('', () => {});",
		"registerCommand(`tpl`, () => {});",
		"registerCommand(123, () => {});",
		"const I = createDecorator();",
		"const I = createDecorator<A>();",
		"server.registerChannel('x');",
		"createProxyIdentifier<>('p');",
		"KeybindingsRegistry.registerKeybindingRule({});",
		"KeybindingsRegistry.registerKeybindingRule({ ['id']: 'x', primary: 1 \
		 });",
		"MenuRegistry.appendMenuItem(MenuId.X, { ['command']: 'c' });",
		"MenuRegistry.appendMenuItem(MenuId.X, null);",
		"registry.registerExtensionPoint({ extensionPoint: `tpl` });",
		"const C = 'c'; registry.registerKeybindingRule({ id: C, primary: \
		 undefined });",
		"registerCommand('\u{00e9}\u{4e2d}', () => {});",
	] {
		let Allocator = Allocator::default();

		let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
			&Allocator,
			Source,
			SourceType::ts(),
		);

		let Hits = Match::Entry::From::Fn(Source, &Parsed.program, &Kinds);

		for Hit in &Hits {
			assert!(!Hit.Key.is_empty(), "empty key from `{Source}`");
		}
	}

	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		"registerCommand('a.b', () => {});",
		SourceType::ts(),
	);

	let Hits: Vec<_> = Match::Entry::From::Fn(
		"registerCommand('a.b', () => {});",
		&Parsed.program,
		&Kinds,
	)
	.into_iter()
	.filter(|Each| Each.ID == "Commands")
	.collect();

	assert_eq!(Hits.len(), 1, "a literal command is still a hit");

	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		"registerCommand('\u{00e9}\u{4e2d}', () => {});",
		SourceType::ts(),
	);

	let Hits: Vec<_> = Match::Entry::From::Fn(
		"registerCommand('\u{00e9}\u{4e2d}', () => {});",
		&Parsed.program,
		&Kinds,
	)
	.into_iter()
	.filter(|Each| Each.ID == "Commands")
	.collect();

	assert_eq!(Hits.len(), 1, "unicode command survives");

	assert_eq!(Hits[0].Key, "\u{00e9}\u{4e2d}");
}

use LibraryRest::Fact::{Analysis::Match, Declaration::Commands};
use oxc_allocator::Allocator;
use oxc_span::SourceType;
