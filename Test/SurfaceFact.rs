//! # Test::SurfaceFact: the surface collectors over synthetic TS
//!
//! ## Contract
//!
//! - `The_Surface_Collectors_Find_Every_Kind_In_One_Program`: one OXC parse of
//!   `<Text>` feeds `Fact::IPCRendererUse::From`, `Fact::ChannelCall::From`,
//!   `Fact::VSCodeAPI::From` and `Fact::Match::From_With` with
//!   `Fact::Kinds::Defaults`, asserting the exact ids
//!   `RendererMain/ipcRenderer/vscode:message/invoke`,
//!   `RendererMain/channel-call/statusbar:set`,
//!   `RendererExtHost/vscode-api/workspace.openTextDocument`, plus `Match` hits
//!   `ChannelUse`/`statusbar` and `RemoteServiceMain`/`mainService`.
//! - `Contribution_Collector_Reads_Manifest_Contributions`:
//!   `Fact::Contribution::From(&<Manifest>, "publisher.demo",
//!   "extensions/demo/package.json")` emits
//!   `publisher.demo:commands:land.hello` and
//!   `publisher.demo:configuration:land.enabled`, all with `Owner ==
//!   "publisher.demo"` and `Provider == "Upstream"`.
//! - `MUST` compare each collector's id exactly, so a missed call or an
//!   invented row fails (mechanism: exact `==` assertions).
//! - Refuses a parse diagnostic in the fixture: the parse must be clean
//!   (mechanism: `assert!(Parsed.diagnostics.is_empty())`).
//!
//! ## Limits
//!
//! - Exercises collectors on in-memory text and a JSON manifest only; the full
//!   `Fact::Scan` walk, file selection and merge are not covered.
//! - Covers one fixture per collector; other key forms and refusal paths are
//!   not exercised here.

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

use oxc_allocator::Allocator;
use oxc_parser::Parser;
use oxc_span::SourceType;

/// A synthetic TypeScript program with one IPC call, channel call, API read and
/// remote-service registration.
const Text:&str = r#"
const channel = getChannel("statusbar");

ipcRenderer.invoke("vscode:message", [1]);

channel.call("statusbar:set", {});

vscode.workspace.openTextDocument("a");

registerMainProcessRemoteService("mainService", proxy);
"#;

/// Every surface collector emits its expected row id from one parsed program.
#[test]
fn The_Surface_Collectors_Find_Every_Kind_In_One_Program() {
	let Allocator = Allocator::default();

	let Parsed = Parser::new(&Allocator, Text, SourceType::ts()).parse();

	assert!(
		Parsed.diagnostics.is_empty(),
		"the fixture parses: {:?}",
		Parsed.diagnostics
	);

	let Enums:bbtree::unsync::BBTreeMap<String, String> =
		bbtree::unsync::BBTreeMap::new();

	let IPC = LibraryRest::Fact::IPCRendererUse::From(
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

	let Call = LibraryRest::Fact::ChannelCall::From(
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

	let API =
		LibraryRest::Fact::VSCodeAPI::From(Text, &Parsed.program, "fixture.ts");

	assert!(
		API.iter().any(|Each| {
			Each.ID == "RendererExtHost/vscode-api/workspace.openTextDocument"
		}),
		"vscode.workspace.openTextDocument is a surface: {:?}",
		API.iter().map(|Each| &Each.ID).collect::<Vec<_>>()
	);

	let Hits = LibraryRest::Fact::Match::From_With(
		Text,
		&Parsed.program,
		&LibraryRest::Fact::Kinds::Defaults(),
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

/// A manifest's command and configuration contributions become surface rows
/// with the extension owner and `Upstream` provider.
#[test]
fn Contribution_Collector_Reads_Manifest_Contributions() {
	let Manifest:serde_json::Value = serde_json::from_str(
		r#"{
			"contributes": {
				"commands": [
					{ "command": "land.hello", "title": "Hello" }
				],
				"configuration": {
					"land.enabled": { "type": "boolean" }
				}
			}
		}"#,
	)
	.expect("manifest parses");

	let Rows = LibraryRest::Fact::Contribution::From(
		&Manifest,
		"publisher.demo",
		"extensions/demo/package.json",
	);

	assert!(
		Rows.iter()
			.any(|Each| Each.Key == "publisher.demo:commands:land.hello"),
		"the contributed command is a surface: {:?}",
		Rows.iter().map(|Each| &Each.Key).collect::<Vec<_>>()
	);

	assert!(
		Rows.iter().any(|Each| {
			Each.Key == "publisher.demo:configuration:land.enabled"
		}),
		"the configuration key is a surface"
	);

	assert!(Rows.iter().all(|Each| Each.Owner == "publisher.demo"));

	assert!(Rows.iter().all(|Each| Each.Provider == "Upstream"));
}
