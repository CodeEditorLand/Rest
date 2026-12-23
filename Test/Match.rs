//! # Test::Match: generic matcher against the hand collector
//!
//! ## Contract
//!
//! - Suite over `Fact::Match::From` and `From_With` against the specific
//!   collectors (`Commands`, `Channels`, `Proxies`, `Services`) and the generic
//!   `Match` rows (`ExtensionPoints`, `Menus`, `Keybindings`) on parsed
//!   TypeScript fixtures.
//! - `MUST` make the generic matcher and the hand collector agree on the same
//!   fixture: the same key, id or service (mechanism: `assert_eq!` on both
//!   results).
//! - `MUST` resolve a channel id through a file-local const, a local object
//!   const, a string-valued enum member and an external enum table (mechanism:
//!   `Channels::From` / `From_With`).
//! - `MUST NOT` emit a hit with an empty key for a malformed, template, numeric
//!   or unicode argument (mechanism: `Hit.Key` assertion).
//! - `MUST` keep only declaration shapes in `Fact::Mine`: a callee with a
//!   string or object argument and a name that is not noise (mechanism:
//!   `Mine::From`).
//!
//! ## Limits
//!
//! - Fixtures are synthetic TypeScript snippets parsed with OXC; no upstream
//!   module is scanned.
//! - The collectors are compared on one fixture each; the suite does not
//!   enumerate every `FactKind`.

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

/// Rest's local lexeme, included so the `R!` macro is in scope.
#[macro_use]
#[path = "../Configuration/Source/Template.rs"]
mod Template;

use LibraryRest::Fact::{Commands, Match};
use oxc_allocator::Allocator;
use oxc_span::SourceType;

/// The generic matcher and the `Commands` collector find the same command key.
#[test]
fn generic_matcher_agrees_with_the_commands_collector() {
	let Source = "registerCommand('workbench.action.foo', () => {});";

	let Allocator = Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::Fn(&Allocator, Source, SourceType::ts());

	assert!(Parsed.diagnostics.is_empty(), "fixture must parse");

	let Kinds = LibraryRest::Fact::Kinds::Defaults();

	let Hits = Match::From(Source, &Parsed.program, &Kinds);

	let Generic:Vec<_> =
		Hits.iter().filter(|Each| Each.ID == "Commands").collect();

	assert_eq!(Generic.len(), 1, "one command hit");

	assert_eq!(Generic[0].Key, "workbench.action.foo");

	let Rows = Commands::From(Source, &Parsed.program);

	assert_eq!(Rows.len(), 1, "one command row");

	assert_eq!(
		Rows[0].ID, Generic[0].Key,
		"the matcher and the collector agree"
	);
}

/// The `Channels` collector reads the channel id, the service heuristic and
/// the target text.
#[test]
fn channels_collector_is_the_generic_matcher() {
	let Source = "server.registerChannel('mainThreadFiles', (ctx) => new \
	              FileChannel(ctx, IFileService));";

	let Allocator = Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::Fn(&Allocator, Source, SourceType::ts());

	assert!(Parsed.diagnostics.is_empty(), "fixture must parse");

	let Rows = LibraryRest::Fact::Channels::From(Source, &Parsed.program);

	assert_eq!(Rows.len(), 1, "one channel row");

	assert_eq!(Rows[0].ID, "mainThreadFiles");

	assert_eq!(Rows[0].Service, "IFileService", "service heuristic survives");

	assert!(Rows[0].Target.contains("FileChannel"), "target text survives");
}

/// A bare identifier handler resolves to its initializer for target text and
/// service interface.
#[test]
fn channels_collector_resolves_a_handler_identifier_to_its_initializer() {
	let Source = "const encryptionChannel = \
	              ProxyChannel.fromService(accessor.\
	              get(IEncryptionMainService), \
	              disposables);\nserver.registerChannel('encryption', \
	              encryptionChannel);";

	let Allocator = Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::Fn(&Allocator, Source, SourceType::ts());

	assert!(Parsed.diagnostics.is_empty(), "fixture must parse");

	let Rows = LibraryRest::Fact::Channels::From(Source, &Parsed.program);

	assert_eq!(Rows.len(), 1, "one channel row");

	assert_eq!(Rows[0].ID, "encryption");

	assert!(
		Rows[0].Target.contains("ProxyChannel.fromService"),
		"the bare identifier handler resolves to its initializer, got: {}",
		Rows[0].Target
	);

	assert_eq!(
		Rows[0].Service, "IEncryptionMainService",
		"the service interface is read from the resolved initializer"
	);
}

/// A channel id held in a file-local const resolves to its string value.
#[test]
fn channels_collector_resolves_a_file_local_const_channel_id() {
	let Source = "const CHANNEL_ID = \
	              'myChannel';\nserver.registerChannel(CHANNEL_ID, new \
	              MyChannel());";

	let Allocator = Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::Fn(&Allocator, Source, SourceType::ts());

	assert!(Parsed.diagnostics.is_empty(), "fixture must parse");

	let Rows = LibraryRest::Fact::Channels::From(Source, &Parsed.program);

	assert_eq!(Rows.len(), 1, "one channel row");

	assert_eq!(
		Rows[0].ID, "myChannel",
		"the identifier channel id resolves through the file-local const"
	);
}

/// A member of a local string-literal object const resolves to its value.
#[test]
fn channels_collector_resolves_a_local_object_const_channel_id() {
	let Source = "const ChannelIds = { AgentHost: 'agentHost', Logger: \
	              'logger' };\nserver.registerChannel(ChannelIds.AgentHost, \
	              handler);";

	let Allocator = Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::Fn(&Allocator, Source, SourceType::ts());

	assert!(Parsed.diagnostics.is_empty(), "fixture must parse");

	let Rows = LibraryRest::Fact::Channels::From(Source, &Parsed.program);

	assert_eq!(Rows.len(), 1, "one channel row");

	assert_eq!(
		Rows[0].ID, "agentHost",
		"a member of a local string-literal object const resolves to its value"
	);
}

/// String-valued enum members become `Enum.Member` pairs and numeric members
/// are skipped.
#[test]
fn enum_collector_reads_string_valued_const_enum_members() {
	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn(
		&Allocator,
		"export const enum AgentHostIPCChannels { Logger = 'logger', \
		 AgentHost = 'agentHost', Numeric = 1 }",
		SourceType::ts(),
	);

	assert!(Parsed.diagnostics.is_empty(), "fixture must parse");

	assert_eq!(
		LibraryRest::Fact::Enums::From(&Parsed.program),
		vec![
			(
				String::from("AgentHostIPCChannels.Logger"),
				String::from("logger"),
			),
			(
				String::from("AgentHostIPCChannels.AgentHost"),
				String::from("agentHost"),
			),
		],
		"string-valued enum members become Enum.Member pairs; numeric ones \
		 are skipped"
	);
}

/// A cross-file enum member channel id resolves through the enum table.
#[test]
fn channels_collector_resolves_an_enum_member_channel_id_through_the_table() {
	let Source =
		"server.registerChannel(AgentHostIPCChannels.Logger, loggerChannel);";

	let Allocator = Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::Fn(&Allocator, Source, SourceType::ts());

	assert!(Parsed.diagnostics.is_empty(), "fixture must parse");

	let mut Enums:bbtree::unsync::BBTreeMap<String, String> =
		bbtree::unsync::BBTreeMap::new();

	Enums.insert(
		String::from("AgentHostIPCChannels.Logger"),
		String::from("logger"),
	);

	let Rows = LibraryRest::Fact::Channels::From_With(
		Source,
		&Parsed.program,
		&LibraryRest::Fact::Kinds::Defaults(),
		&Enums,
	);

	assert_eq!(Rows.len(), 1, "one channel row");

	assert_eq!(
		Rows[0].ID, "logger",
		"a cross-file enum member channel id resolves through the enum table"
	);
}

/// The `Proxies` collector reads the proxy id and its type argument.
#[test]
fn proxies_collector_is_the_generic_matcher() {
	let Source = "const MainContext = \
	              createProxyIdentifier<MainContextShape>('MainContext');";

	let Allocator = Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::Fn(&Allocator, Source, SourceType::ts());

	assert!(Parsed.diagnostics.is_empty(), "fixture must parse");

	let Rows = LibraryRest::Fact::Proxies::From(Source, &Parsed.program);

	assert_eq!(Rows.len(), 1, "one proxy row");

	assert_eq!(Rows[0].ID, "MainContext");

	assert_eq!(Rows[0].Interface, "MainContextShape", "type argument survives");
}

/// The generic matcher reports an extension point under `ExtensionPoints`.
#[test]
fn extension_points_collector_is_the_generic_matcher() {
	let Source = "registry.registerExtensionPoint({ extensionPoint: \
	              'configuration', jsonSchema: {} });";

	let Allocator = Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::Fn(&Allocator, Source, SourceType::ts());

	assert!(Parsed.diagnostics.is_empty(), "fixture must parse");

	let Kinds = LibraryRest::Fact::Kinds::Defaults();

	let Hits:Vec<_> = Match::From(Source, &Parsed.program, &Kinds)
		.into_iter()
		.filter(|Each| Each.ID == "ExtensionPoints")
		.collect();

	assert_eq!(Hits.len(), 1, "one extension point hit");

	assert_eq!(Hits[0].Key, "configuration");
}

/// The generic matcher reports a menu item with its `command`, `group` and
/// `when` properties.
#[test]
fn menus_collector_is_the_generic_matcher() {
	let Source = "MenuRegistry.appendMenuItem(MenuId.EditorContext, { \
	              command: 'my.command', group: '1_modification', when: \
	              'editorHasSelection' });";

	let Allocator = Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::Fn(&Allocator, Source, SourceType::ts());

	assert!(Parsed.diagnostics.is_empty(), "fixture must parse");

	let Kinds = LibraryRest::Fact::Kinds::Defaults();

	let Hits:Vec<_> = Match::From(Source, &Parsed.program, &Kinds)
		.into_iter()
		.filter(|Each| Each.ID == "Menus")
		.collect();

	assert_eq!(Hits.len(), 1, "one menu hit");

	let Prop = |Name:&str| {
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

/// The generic matcher resolves a const keybinding id and keeps its key text.
#[test]
fn keybindings_collector_is_the_generic_matcher() {
	let Source = "const OPEN = \
	              'workbench.action.open';\nKeybindingsRegistry.\
	              registerKeybindingRule({ id: OPEN, primary: KeyMod.CtrlCmd \
	              | KeyCode.KeyO, when: 'editorFocus' });";

	let Allocator = Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::Fn(&Allocator, Source, SourceType::ts());

	assert!(Parsed.diagnostics.is_empty(), "fixture must parse");

	let Kinds = LibraryRest::Fact::Kinds::Defaults();

	let Hits:Vec<_> = Match::From(Source, &Parsed.program, &Kinds)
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

/// The `Services` collector reads the service id, symbol and referenced names.
#[test]
fn services_collector_is_the_generic_matcher() {
	let Source =
		"const IFileService = createDecorator<IFileService>('fileService');";

	let Allocator = Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::Fn(&Allocator, Source, SourceType::ts());

	assert!(Parsed.diagnostics.is_empty(), "fixture must parse");

	let (Rows, Names) =
		LibraryRest::Fact::Services::From(Source, &Parsed.program);

	assert_eq!(Rows.len(), 1, "one service row");

	assert_eq!(Rows[0].ID, "fileService");

	assert_eq!(Rows[0].Symbol, "IFileService");

	assert!(Names.contains("IFileService"), "referenced names survive");
}

/// Malformed, template, numeric and unicode arguments yield no hit with an
/// empty key; a literal and a unicode command still match.
#[test]
fn the_matcher_survives_odd_inputs() {
	let Kinds = LibraryRest::Fact::Kinds::Defaults();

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

		let Parsed = Syntactic::TypeScript::Parse::Fn(
			&Allocator,
			Source,
			SourceType::ts(),
		);

		let Hits = Match::From(Source, &Parsed.program, &Kinds);

		for Hit in &Hits {
			assert!(!Hit.Key.is_empty(), "empty key from `{Source}`");
		}
	}

	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn(
		&Allocator,
		"registerCommand('a.b', () => {});",
		SourceType::ts(),
	);

	let Hits:Vec<_> = Match::From(
		"registerCommand('a.b', () => {});",
		&Parsed.program,
		&Kinds,
	)
	.into_iter()
	.filter(|Each| Each.ID == "Commands")
	.collect();

	assert_eq!(Hits.len(), 1, "a literal command is still a hit");

	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn(
		&Allocator,
		"registerCommand('\u{00e9}\u{4e2d}', () => {});",
		SourceType::ts(),
	);

	let Hits:Vec<_> = Match::From(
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

/// `Mine::From` keeps callees with a string or object argument and drops noise
/// names.
#[test]
fn the_miner_keeps_only_declaration_shapes() {
	let Source = "registerFoo('id'); localize('key', []); add('x'); \
	              registerBar({}); registerBaz(123); registerQux(SomeConst); \
	              _register('x'); tiny('x'); createThing('x');";

	let Allocator = Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::Fn(&Allocator, Source, SourceType::ts());

	assert!(Parsed.diagnostics.is_empty(), "fixture must parse");

	let Hits = LibraryRest::Fact::Mine::From(Source, &Parsed.program);

	let Mut:Vec<&str> = Hits.iter().map(|Each| Each.Motif.as_str()).collect();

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
