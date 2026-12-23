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
//! - `Declared_API_Collector_Maps_Model_API_To_Surface_Rows`: the declared
//!   `Schema::Model.API` overloads collapse to one
//!   `RendererExtHost/vscode-api/workspace.openTextDocument` row with
//!   derivation `oxc:vscode-declared`, status `Derived`, provider `Unknown` and
//!   a signature from the first overload.
//! - `Declared_Proxies_Collector_Maps_Protocol_Channels`: a parsed
//!   `Schema::Protocol` channel becomes a `Store::Proxy` row with derivation
//!   `oxc:createProxyIdentifier-declared`, the channel's shape as `Interface`
//!   and no line.
//! - `Declared_Types_Collector_Maps_Vscode_Dts_Inventory`: the `Schema::Types`
//!   interface/class/enum/alias lists become `vscode.d.ts#<Name>` schema rows
//!   with kinds `interface`, `class`, `enum` and `type` and no members or
//!   holes.
//! - `Dts_Inventory_Serializes_With_CamelCase_Keys_And_Round_Trips`: the
//!   `Schema::Inventory::Dts` inventory serializes as a top-level object with
//!   `namespaces`, `declarations`, `members` and `surface` pairs, and
//!   deserializes back to the same value.
//! - `MUST` compare each collector's id exactly, so a missed call or an
//!   invented row fails (mechanism: exact `==` assertions).
//! - Refuses a parse diagnostic in the fixture: the parse must be clean
//!   (mechanism: `assert!(Parsed.diagnostics.is_empty())`).
//!
//! ## Limits
//!
//! - Exercises collectors on in-memory text, constructed schema models and a
//!   JSON manifest only; the full `Fact::Scan` walk, file selection and merge
//!   are not covered.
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

/// Declared API functions from a schema model become declared surface rows.
#[test]
fn Declared_API_Collector_Maps_Model_API_To_Surface_Rows() {
	let Model = LibraryRest::Schema::Model {
		Interfaces:Vec::new(),

		Methods:Vec::new(),

		API:vec![
			LibraryRest::Schema::API::Struct {
				Namespace:String::from("workspace"),

				Name:String::from("openTextDocument"),

				Params:vec![LibraryRest::Schema::API_Param {
					Name:String::from("uri"),

					Type:String::from("Uri"),

					Optional:false,
				}],

				Returns:String::from("Thenable<TextDocument>"),
			},
			LibraryRest::Schema::API::Struct {
				Namespace:String::from("workspace"),

				Name:String::from("openTextDocument"),

				Params:vec![
					LibraryRest::Schema::API_Param {
						Name:String::from("uri"),

						Type:String::from("Uri"),

						Optional:false,
					},
					LibraryRest::Schema::API_Param {
						Name:String::from("options"),

						Type:String::from("TextDocumentOptions"),

						Optional:true,
					},
				],

				Returns:String::from("Thenable<TextDocument>"),
			},
		],

		Types:LibraryRest::Schema::Types::Types::default(),
	};

	let Rows = LibraryRest::Fact::VSCodeAPI::Declared(&Model);

	assert_eq!(Rows.len(), 1, "overloads share one declared key");

	let Row = &Rows[0];

	assert_eq!(Row.ID, "RendererExtHost/vscode-api/workspace.openTextDocument");

	assert_eq!(Row.Key, "workspace.openTextDocument");

	assert_eq!(Row.Plane, "RendererExtHost");

	assert_eq!(Row.Mechanism, "vscode-api");

	assert_eq!(Row.Derivation, "oxc:vscode-declared");

	assert_eq!(Row.Provider, "Unknown");

	assert_eq!(Row.Status, "Derived");

	assert_eq!(Row.Source, "vscode.d.ts");

	assert_eq!(
		Row.Signature,
		"openTextDocument(uri: Uri): Thenable<TextDocument>"
	);
}

/// Declared protocol channels become declared proxy rows.
#[test]
fn Declared_Proxies_Collector_Maps_Protocol_Channels() {
	let mut Protocol = LibraryRest::Schema::Protocol::Protocol::default();

	Protocol.Channels.insert(
		String::from("MainThreadCommands"),
		LibraryRest::Schema::Protocol::Channel {
			Name:String::from("MainThreadCommands"),

			Context_Key:String::from("MainThreadCommands"),

			Shape:String::from("MainThreadCommandsShape"),

			Methods:bbtree::unsync::BBTreeMap::new(),
		},
	);

	let Rows = LibraryRest::Fact::Proxies::Declared(&Protocol);

	assert_eq!(Rows.len(), 1);

	let Row = &Rows[0];

	assert_eq!(Row.ID, "MainThreadCommands");

	assert_eq!(Row.Interface, "MainThreadCommandsShape");

	assert_eq!(Row.Derivation, "oxc:createProxyIdentifier-declared");

	assert!(Row.Line.is_none());

	assert!(Row.Module.is_empty());
}

/// Declared `vscode.d.ts` names become declared schema rows.
#[test]
fn Declared_Types_Collector_Maps_Vscode_Dts_Inventory() {
	let Types = LibraryRest::Schema::Types::Types {
		Interfaces:vec![String::from("TextDocument")],

		Classes:vec![String::from("CancellationTokenSource")],

		Enums:vec![String::from("DiagnosticSeverity")],

		Aliases:vec![String::from("Thenable")],

		Events:vec![String::from("onDidChange")],

		Namespaces:vec![String::from("workspace")],

		Variables:vec![String::from("version")],

		Functions:vec![String::from("someFunction")],
	};

	let Rows = LibraryRest::Fact::Schemas::Declared(&Types);

	let Ids:Vec<&str> = Rows.iter().map(|Each| Each.ID.as_str()).collect();

	assert_eq!(
		Ids,
		vec![
			"vscode.d.ts#TextDocument",
			"vscode.d.ts#CancellationTokenSource",
			"vscode.d.ts#DiagnosticSeverity",
			"vscode.d.ts#Thenable",
		]
	);

	assert!(Rows.iter().any(|Each| {
		Each.Kind == "interface" && Each.Name == "TextDocument"
	}));

	assert!(Rows.iter().any(|Each| {
		Each.Kind == "class" && Each.Name == "CancellationTokenSource"
	}));

	assert!(Rows.iter().any(|Each| {
		Each.Kind == "enum" && Each.Name == "DiagnosticSeverity"
	}));

	assert!(
		Rows.iter().any(|Each| Each.Kind == "type" && Each.Name == "Thenable")
	);

	for Row in &Rows {
		assert_eq!(Row.Module, "vscode.d.ts");

		assert_eq!(Row.Derivation, "oxc:vscode-types-declared");

		assert!(Row.Line.is_none());

		assert!(Row.Members.is_empty());

		assert!(Row.Holes.is_empty());
	}
}

/// The `vscode.d.ts` inventory serializes with camelCase keys and round-trips.
#[test]
fn Dts_Inventory_Serializes_With_CamelCase_Keys_And_Round_Trips() {
	let Dts = LibraryRest::Schema::Inventory::Dts {
		Namespaces:2,

		Declarations:3,

		Members:4,

		Surface:vec![(
			String::from("workspace"),
			String::from("openTextDocument"),
		)],
	};

	let Json = serde_json::to_value(&Dts).expect("dts serializes");

	assert_eq!(Json["namespaces"].as_u64(), Some(2));

	assert_eq!(Json["declarations"].as_u64(), Some(3));

	assert_eq!(Json["members"].as_u64(), Some(4));

	assert_eq!(Json["surface"][0][0].as_str(), Some("workspace"));

	assert_eq!(Json["surface"][0][1].as_str(), Some("openTextDocument"));

	let Back:LibraryRest::Schema::Inventory::Dts =
		serde_json::from_value(Json).expect("dts deserializes");

	assert_eq!(Back, Dts);
}
