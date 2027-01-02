//! # Test::Static::EveryDeclaredKindMatchesItsFixture: each declared kind matches its fixture and the four named keys are exact

/// Each declared kind matches its fixture and the four named keys are exact.
#[test]
pub fn Fn() {
	let Source = r#"
registerCommand('workbench.action.foo', () => {});

const IService = createDecorator('service');

server.registerChannel('channel');

server.getChannel('channelUse');

registerMainProcessRemoteService('mainRemote');

registerSharedProcessRemoteService('sharedRemote');

createProxyIdentifier('proxy');

KeybindingsRegistry.registerKeybindingRule({ id: 'keybinding', primary: 1 });

ExtensionsRegistry.registerExtensionPoint({ extensionPoint: 'point' });

MenuRegistry.appendMenuItem(MenuId.X, { command: 'menu', group: 'g' });

"#;

	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		Source,
		SourceType::ts(),
	);

	assert!(Parsed.diagnostics.is_empty(), "fixture must parse");

	let Kinds = Kinds::Defaults::Fn();

	assert_eq!(Kinds.len(), 10, "ten declared fact kinds");

	for Kind in &Kinds {
		assert!(!Kind.ID.is_empty(), "kind id");

		assert!(!Kind.Node.is_empty(), "{} node", Kind.ID);

		assert!(!Kind.Callee.is_empty(), "{} callee", Kind.ID);

		assert!(Kind.Claimed, "{} is claimed", Kind.ID);
	}

	let Hits = Match::Entry::From::Fn(Source, &Parsed.program, &Kinds);

	for Kind in &Kinds {
		assert!(
			Hits.iter().any(|Each| Each.ID == Kind.ID),
			"declared kind `{}` matched nothing",
			Kind.ID
		);
	}

	for Hit in &Hits {
		assert!(!Hit.Key.is_empty(), "empty key from kind `{}`", Hit.ID);

		assert!(Hit.Line > 0, "line for `{}`", Hit.ID);
	}

	let Commands: Vec<_> =
		Hits.iter().filter(|Each| Each.ID == "Commands").collect();

	assert_eq!(Commands.len(), 1);

	assert_eq!(Commands[0].Key, "workbench.action.foo");

	let Services: Vec<_> =
		Hits.iter().filter(|Each| Each.ID == "Services").collect();

	assert_eq!(Services.len(), 1);

	assert_eq!(Services[0].Key, "service");

	let Keybindings: Vec<_> =
		Hits.iter().filter(|Each| Each.ID == "Keybindings").collect();

	assert_eq!(Keybindings.len(), 1);

	assert_eq!(Keybindings[0].Key, "keybinding");

	let Menus: Vec<_> = Hits.iter().filter(|Each| Each.ID == "Menus").collect();

	assert_eq!(Menus.len(), 1);

	assert_eq!(Menus[0].Key, "menu");
}

use LibraryRest::Fact::Analysis::{Kinds, Match};
use oxc_allocator::Allocator;
use oxc_span::SourceType;
