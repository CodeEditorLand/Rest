//! # Rest::Test::SurfaceFact: the surface collectors over synthetic TS
//!
//! ## What this is
//!
//! Parses one small TypeScript program with OXC and runs the surface
//! collectors over the same AST: `IpcRendererUse`, `ChannelCall`, `VscodeApi`
//! and the generic `Match` rows `ChannelUse` / `RemoteServiceMain`. Each
//! collector must emit the expected `Store::Surface` row.
//!
//! ## What it refuses
//!
//! - A collector that misses a call or invents a row: the id is compared
//!   exactly.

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

const Text:&str = r#"
const channel = getChannel("statusbar");

ipcRenderer.invoke("vscode:message", [1]);

channel.call("statusbar:set", {});

vscode.workspace.openTextDocument("a");

registerMainProcessRemoteService("mainService", proxy);
"#;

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

	let Ipc = Rest::Fact::IpcRendererUse::From(
		Text,
		&Parsed.program,
		"fixture.ts",
		&Enums,
	);

	assert!(
		Ipc.iter().any(|Each| {
			Each.Id == "RendererMain/ipcRenderer/vscode:message/invoke"
		}),
		"ipcRenderer.invoke is a surface: {:?}",
		Ipc.iter().map(|Each| &Each.Id).collect::<Vec<_>>()
	);

	let Call = Rest::Fact::ChannelCall::From(
		Text,
		&Parsed.program,
		"fixture.ts",
		&Enums,
	);

	assert!(
		Call.iter()
			.any(|Each| Each.Id == "RendererMain/channel-call/statusbar:set"),
		"channel.call is a surface: {:?}",
		Call.iter().map(|Each| &Each.Id).collect::<Vec<_>>()
	);

	let Api = Rest::Fact::VscodeApi::From(Text, &Parsed.program, "fixture.ts");

	assert!(
		Api.iter().any(|Each| {
			Each.Id == "RendererExtHost/vscode-api/workspace.openTextDocument"
		}),
		"vscode.workspace.openTextDocument is a surface: {:?}",
		Api.iter().map(|Each| &Each.Id).collect::<Vec<_>>()
	);

	let Hits = Rest::Fact::Match::From_With(
		Text,
		&Parsed.program,
		&Rest::Fact::Kinds::Defaults(),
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

	let Rows = Rest::Fact::Contribution::From(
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
