//! # Test::SurfaceFact: the surface collectors over synthetic TS
//!
//! ## Contract
//!
//! - `The_Surface_Collectors_Find_Every_Kind_In_One_Program`: one OXC parse of
//!   `<Text>` feeds `Fact::Surface::IPCRendererUse::From`,
//!   `Fact::Surface::ChannelCall::From`, `Fact::Surface::VSCodeAPI::From` and
//!   `Fact::Analysis::Match::Entry::From_With` with
//!   `Fact::Analysis::Kinds::Defaults`, asserting the exact ids
//!   `RendererMain/ipcRenderer/vscode:message/invoke`,
//!   `RendererMain/channel-call/statusbar:set`,
//!   `RendererExtHost/vscode-api/workspace.openTextDocument`, plus `Match` hits
//!   `ChannelUse`/`statusbar` and `RemoteServiceMain`/`mainService`.
//! - `Contribution_Collector_Reads_Manifest_Contributions`:
//!   `Fact::Surface::Contribution::From(&<Manifest>, "publisher.demo",
//!   "extensions/demo/package.json")` emits
//!   `publisher.demo:commands:land.hello` and
//!   `publisher.demo:configuration:land.enabled`, all with `Owner ==
//!   "publisher.demo"` and `Provider == "Upstream"`.
//! - `Declared_API_Collector_Maps_Model_API_To_Surface_Rows`: the declared
//!   `Schema::Shape::Model::ShapeModelRow` API overloads collapse to one
//!   `RendererExtHost/vscode-api/workspace.openTextDocument` row with
//!   derivation `oxc:vscode-declared`, status `Derived`, provider `Unknown` and
//!   a signature from the first overload.
//! - `Declared_Proxies_Collector_Maps_Protocol_Channels`: a parsed
//!   `Schema::Protocol` channel becomes a `Store::Contract::Proxy` row with
//!   derivation `oxc:createProxyIdentifier-declared`, the channel's shape as
//!   `Interface` and no line.
//! - `Declared_Types_Collector_Maps_VSCode_Dts_Inventory`: the `Schema::Types`
//!   interface/class/enum/alias lists become `vscode.d.ts#<Name>` schema rows
//!   with kinds `interface`, `class`, `enum` and `type` and no members or
//!   holes.
//! - `Dts_Inventory_Serializes_With_CamelCase_Keys_And_Round_Trips`: the
//!   `Schema::Inventory::Dts::InventoryDts` inventory serializes as a top-level
//!   object with `namespaces`, `declarations`, `members` and typed `surface`
//!   member rows (`namespace`, `name`, `kind`, `documentation`), and
//!   deserializes back to the same value.
//! - `Dts_Inventory_Walks_Non_Exported_Ambient_Namespaces`: a bare `namespace`
//!   inside `declare module 'vscode'` contributes a namespace and its exported
//!   typed surface member rows (declared kind plus raw leading JSDoc block);
//!   non-exported namespace members are skipped and nested namespace
//!   declarations count as one member without descending.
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

#[path = "SurfaceFact/Support.rs"]
pub mod Support;
#[path = "SurfaceFact/Surface.rs"]
pub mod Surface;
#[path = "SurfaceFact/Schema.rs"]
pub mod Schema;
