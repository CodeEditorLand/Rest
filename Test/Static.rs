//! # Test::Static: every declared `FactKind` matches its fixture
//!
//! ## Contract
//!
//! - Suite over `Fact::Kinds::Defaults` and `Fact::Match::From`: the ten
//!   declared kinds carry an id, a node, a callee and `Claimed`, each kind
//!   matches its fixture, and every hit has a non-empty key and a positive
//!   line.
//! - `MUST` make `Commands`, `Services`, `Keybindings` and `Menus` each match
//!   exactly one fixture with the expected key (mechanism: `assert_eq!`).
//! - `MUST` leave an unknown callee unmatched (mechanism: `Hits.is_empty()`).
//! - The accessor exposes the terminal link, completion, quick-fix and profile
//!   provider registries and their `*Service` aliases (mechanism: source text).
//!
//! ## Limits
//!
//! - One synthetic TypeScript source covers all ten kinds; no upstream file is
//!   scanned.
//! - Asserts the four keys named above, not the keys of `Channels`,
//!   `ChannelUse`, `RemoteServiceMain`, `RemoteServiceShared`, `Proxies` or
//!   `ExtensionPoints`.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use LibraryRest::Fact::{Kinds, Match};
use oxc_allocator::Allocator;
use oxc_parser::Parser;
use oxc_span::SourceType;

/// Each declared kind matches its fixture and the four named keys are exact.
#[test]
fn every_declared_kind_matches_its_fixture() {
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

	let Parsed = Parser::new(&Allocator, Source, SourceType::ts()).parse();

	assert!(Parsed.diagnostics.is_empty(), "fixture must parse");

	let Kinds = Kinds::Defaults();

	assert_eq!(Kinds.len(), 10, "ten declared fact kinds");

	for Kind in &Kinds {
		assert!(!Kind.ID.is_empty(), "kind id");

		assert!(!Kind.Node.is_empty(), "{} node", Kind.ID);

		assert!(!Kind.Callee.is_empty(), "{} callee", Kind.ID);

		assert!(Kind.Claimed, "{} is claimed", Kind.ID);
	}

	let Hits = Match::From(Source, &Parsed.program, &Kinds);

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

	let Commands:Vec<_> =
		Hits.iter().filter(|Each| Each.ID == "Commands").collect();

	assert_eq!(Commands.len(), 1);

	assert_eq!(Commands[0].Key, "workbench.action.foo");

	let Services:Vec<_> =
		Hits.iter().filter(|Each| Each.ID == "Services").collect();

	assert_eq!(Services.len(), 1);

	assert_eq!(Services[0].Key, "service");

	let Keybindings:Vec<_> =
		Hits.iter().filter(|Each| Each.ID == "Keybindings").collect();

	assert_eq!(Keybindings.len(), 1);

	assert_eq!(Keybindings[0].Key, "keybinding");

	let Menus:Vec<_> = Hits.iter().filter(|Each| Each.ID == "Menus").collect();

	assert_eq!(Menus.len(), 1);

	assert_eq!(Menus[0].Key, "menu");
}

/// An unknown callee matches no declared kind.
#[test]
fn an_unknown_kind_is_inert() {
	let Source = "registerUnknown('x');";

	let Allocator = Allocator::default();

	let Parsed = Parser::new(&Allocator, Source, SourceType::ts()).parse();

	assert!(
		Match::From(Source, &Parsed.program, &Kinds::Defaults()).is_empty(),
		"no declared kind matches an unknown callee"
	);
}

/// The Rest polyfill writes `vscode-file://` PUT/POST bodies through
/// `Channel.FileWrite`, and the accessor exposes coverage application to Sky.
#[test]
fn file_protocol_writes_and_test_coverage_accessor_are_wired() {
	let FileProtocol = include_str!(
		"../Configuration/Source/Rewrite/Polyfill/FileProtocol.ts"
	);

	assert!(FileProtocol.contains("\"PUT\" || method === \"POST\""));

	assert!(FileProtocol.contains("Channel.FileWrite"));

	let Accessor = include_str!(
		"../Configuration/Source/Rewrite/Program/Payload/CELExposeAccessor.ts"
	);

	assert!(Accessor.contains("TestCoverage"));

	assert!(Accessor.contains("ApplyTestCoverage"));
}

/// The accessor exposes every terminal provider callback registry.
#[test]
fn terminal_provider_accessors_are_exposed() {
	let Accessor = include_str!(
		"../Configuration/Source/Rewrite/Program/Payload/CELExposeAccessor.ts"
	);

	for Name in [
		"TerminalLinkProvider",
		"TerminalLinkProviderService",
		"TerminalCompletion",
		"TerminalCompletionService",
		"TerminalQuickFix",
		"TerminalQuickFixService",
		"TerminalProfile",
		"TerminalProfileService",
	] {
		assert!(
			Accessor.contains(&format!("{Name}: Resolve(")),
			"the accessor exposes {Name}"
		);
	}

	for Service in [
		"ITerminalLinkProviderService",
		"ITerminalCompletionService",
		"ITerminalQuickFixService",
		"ITerminalProfileService",
	] {
		assert!(
			Accessor.contains(Service),
			"the accessor imports {Service}"
		);
	}
}
