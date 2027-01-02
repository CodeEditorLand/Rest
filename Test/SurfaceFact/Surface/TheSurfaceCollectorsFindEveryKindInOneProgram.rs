//! # Test::SurfaceFact::Surface::TheSurfaceCollectorsFindEveryKindInOneProgram: every surface collector emits its expected row id from one parsed program

/// Every surface collector emits its expected row id from one parsed program.
#[test]
pub fn Fn() {
	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		Text,
		SourceType::ts(),
	);

	assert!(
		Parsed.diagnostics.is_empty(),
		"the fixture parses: {:?}",
		Parsed.diagnostics
	);

	let Enums: bbtree::unsync::BBTreeMap<String, String> =
		bbtree::unsync::BBTreeMap::new();

	let IPC = LibraryRest::Fact::Surface::IPCRendererUse::From::Fn(
		Text,
		&Parsed.program,
		"fixture.ts",
		&Enums,
	);

	assert!(
		IPC.iter().any(|Each| {
			Each.ID == "RendererMain/ipcRenderer/vscode:message/invoke"
		}),
		"ipcRenderer.invoke is a surface: {:?}",
		IPC.iter().map(|Each| &Each.ID).collect::<Vec<_>>()
	);

	let Call = LibraryRest::Fact::Surface::ChannelCall::From::Fn(
		Text,
		&Parsed.program,
		"fixture.ts",
		&Enums,
	);

	assert!(
		Call.iter()
			.any(|Each| Each.ID == "RendererMain/channel-call/statusbar:set"),
		"channel.call is a surface: {:?}",
		Call.iter().map(|Each| &Each.ID).collect::<Vec<_>>()
	);

	let API = LibraryRest::Fact::Surface::VSCodeAPI::From::Fn(
		Text,
		&Parsed.program,
		"fixture.ts",
	);

	assert!(
		API.iter().any(|Each| {
			Each.ID == "RendererExtHost/vscode-api/workspace.openTextDocument"
		}),
		"vscode.workspace.openTextDocument is a surface: {:?}",
		API.iter().map(|Each| &Each.ID).collect::<Vec<_>>()
	);

	let Hits = LibraryRest::Fact::Analysis::Match::Entry::From_With::Fn(
		Text,
		&Parsed.program,
		&LibraryRest::Fact::Analysis::Kinds::Defaults::Fn(),
		&Enums,
	);

	assert!(
		Hits.iter()
			.any(|Each| Each.ID == "ChannelUse" && Each.Key == "statusbar"),
		"getChannel is a ChannelUse hit"
	);

	assert!(
		Hits.iter().any(|Each| {
			Each.ID == "RemoteServiceMain" && Each.Key == "mainService"
		}),
		"registerMainProcessRemoteService is a RemoteServiceMain hit"
	);
}

use oxc_allocator::Allocator;
use oxc_span::SourceType;

use crate::Support::Text::Const as Text;
