//! # Test::TauriConfig: Mountain's Tauri config reflected with origins
//!
//! ## Contract
//!
//! - `Fact::TauriConfig::Fn(<tauri.conf.json>)` reflects every config entry
//!   into `Common::TauriConfig::Row` with `Key`, `Value`, `Kind` and `Origin`
//!   (`Element/Mountain/tauri.conf.json:<line>`).
//! - `MUST` reflect `identifier`, `productName` and the bundle entries (e.g.
//!   `bundle.icon`, `bundle.externalBin[0]`), including container rows.
//! - `MUST` carry an origin on every row ending in `tauri.conf.json:<digits>`.
//! - `MUST` write a non-empty `tauriConfig.json` table.
//!
//! ## Limits
//!
//! - Reads the authored Mountain config only; asserts representative rows, not
//!   the full table.
//!
//! Because: the Tauri configuration is Mountain's declaration, and it lies
//! outside Rest's pinned VS Code source scan.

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

use std::path::PathBuf;

use Rest::Fact::TauriConfig;

/// Reflect Mountain's `tauri.conf.json` and assert its representative rows.
#[test]
fn UpstreamTauriConfigIsReflected() {
	let Path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../Mountain/tauri.conf.json");

	let Rows = TauriConfig::Fn(&Path).expect("the Tauri config is reflected");

	assert!(!Rows.is_empty(), "the config entries are reflected");

	for Each in &Rows {
		assert!(!Each.Origin.is_empty(), "every row carries its origin");

		assert!(
			Each.Origin.starts_with("Element/Mountain/tauri.conf.json:"),
			"every origin names the Mountain config: {}",
			Each.Origin
		);

		let Line = Each
			.Origin
			.rsplit_once(':')
			.map(|(_, Digits)| Digits)
			.expect("the origin carries a line number");

		assert!(
			!Line.is_empty() && Line.bytes().all(|Each| Each.is_ascii_digit()),
			"the origin line is numeric: {}",
			Each.Origin
		);

		assert!(!Each.Key.is_empty(), "every row carries a dotted key");

		assert!(
			matches!(
				Each.Kind.as_str(),
				"string" | "number" | "bool" | "null" | "array" | "object"
			),
			"every row carries a known kind: {}",
			Each.Kind
		);
	}

	let Identifier = Rows
		.iter()
		.find(|Each| Each.Key == "identifier")
		.expect("the identifier row is reflected");

	assert_eq!(Identifier.Value, "fiddee.editor.binary");

	assert_eq!(Identifier.Kind, "string");

	let ProductName = Rows
		.iter()
		.find(|Each| Each.Key == "productName")
		.expect("the productName row is reflected");

	assert_eq!(ProductName.Value, "Mountain");

	assert_eq!(ProductName.Kind, "string");

	let Version = Rows
		.iter()
		.find(|Each| Each.Key == "version")
		.expect("the version row is reflected");

	assert_eq!(Version.Value, "0.0.1");

	let Icon = Rows
		.iter()
		.find(|Each| Each.Key == "bundle.icon")
		.expect("the bundle.icon row is reflected");

	assert_eq!(Icon.Kind, "array");

	assert!(!Icon.Value.is_empty(), "the container row carries JSON text");

	let IconItem = Rows
		.iter()
		.find(|Each| Each.Key == "bundle.icon[0]")
		.expect("the first icon entry is reflected");

	assert_eq!(IconItem.Value, "icons/32x32.png");

	assert_eq!(IconItem.Kind, "string");

	let External = Rows
		.iter()
		.find(|Each| Each.Key == "bundle.externalBin[0]")
		.expect("the first external binary is reflected");

	assert_eq!(External.Value, "Binary/node");

	let Nested = Rows
		.iter()
		.find(|Each| Each.Key == "bundle.macOS.dmg.windowSize.width")
		.expect("a nested scalar row is reflected");

	assert_eq!(Nested.Value, "800");

	assert_eq!(Nested.Kind, "number");
}

/// Writing the reflected rows produces a non-empty JSON table.
#[test]
fn TauriConfigTableIsWritten() {
	let Path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../Mountain/tauri.conf.json");

	let Rows = TauriConfig::Fn(&Path).expect("the Tauri config is reflected");

	let Dir = tempfile::tempdir().expect("a temporary output directory");

	let Written =
		TauriConfig::Write(Dir.path(), &Rows).expect("the table is written");

	assert_eq!(Written, Rows.len());

	let Text = std::fs::read_to_string(Dir.path().join("tauriConfig.json"))
		.expect("the generated table is readable");

	assert!(!Text.trim().is_empty(), "the generated JSON is non-empty");

	let Parsed:Vec<Common::TauriConfig::Row::Row> =
		serde_json::from_str(&Text).expect("the generated table is valid JSON");

	assert_eq!(Parsed.len(), Rows.len());
}
