//! # Fact::VSCodeSchema: VS Code's language-feature schema derived and written
//!
//! ## Contract
//!
//! - `Fn(<Dir>) -> Result<usize, String>`: derives the VS Code schema model
//!   through `crate::Schema::Model_Fn` from the upstream `languageFeatures.ts`
//!   and `extHost.api.impl.ts` under the Editor root
//!   (`crate::Layout::Default::Fn().Dependency`), parses `extHost.protocol.ts`
//!   through `crate::Schema::Inventory::Parse::Protocol` and
//!   `crate::Schema::Protocol::Parse`, parses `vscode.d.ts` through
//!   `crate::Schema::Inventory::Parse::Fn`, serializes every model as pretty
//!   JSON and writes `<Dir>/vscode-schema.json`, `<Dir>/vscode-api.json`,
//!   `<Dir>/vscode-protocol.json`, `<Dir>/vscode-types.json` and
//!   `<Dir>/vscode-dts.json`; returns the number of files written (5).
//! - `MUST` compute the Editor root from
//!   `crate::Layout::Default::Fn().Dependency`
//!   (`../../Dependency/Microsoft/Dependency/Editor`), never from a hard-coded
//!   checkout path (mechanism: `Layout::Default`).
//! - `MUST` reuse the borrowed parser (`crate::Schema::Model_Fn`, the Rest
//!   parser, not `Store::Schema`) rather than re-deriving the model here
//!   (mechanism: one call into the Schema module).
//! - `MUST` write declared API surfaces, declared protocol inventory/proxy
//!   rows, declared `vscode.d.ts` types and the `vscode.d.ts` declaration
//!   inventory to the new declared tables only, leaving the existing fact
//!   tables and pins untouched.
//! - Refuses a parse failure or an unwritable directory/file as `Err` naming
//!   the path (mechanism: `Result`; the parser's messages already name the
//!   source file, and the write errors name the table path).
//!
//! ## Limits
//!
//! - The schema sources lie inside the pinned VS Code tree but outside
//!   `Fact::Scan`, so this collector runs as a side pass from
//!   `CLI::Run::Fact::Fn`, not from `Fact::Scan`.
//! - Writes `vscode-schema.json`, `vscode-api.json`, `vscode-protocol.json`,
//!   `vscode-types.json` and `vscode-dts.json`; it does not touch the existing
//!   fact tables or pins (`surfaces.json`, `proxies.json`, `schemas.json`,
//!   ...).
//! - Does not sort or validate the model; it is written as parsed.
//! - Creates the directory when absent.
//!
//! Because: Rest already owns the VS Code schema parser (`crate::Schema`), and
//! consumers read the generated fact tree; writing the borrowed model there
//! lets consumers read one derived schema instead of hand-writing a copy.

use std::path::{Path, PathBuf};

/// The declared protocol table written beside `vscode-schema.json`.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Protocol_Table {
	/// Full parsed `extHost.protocol.ts` model (channels, aliases, shapes).
	Protocol:crate::Schema::Protocol::Protocol,

	/// Inventory counts and shape method/signature lists.
	Inventory:crate::Schema::Inventory::Protocol,

	/// Declared proxy identifier rows.
	Proxies:Vec<Store::Proxy::Type>,
}

/// Derive the VS Code schema and declared tables into `<Dir>`.
///
/// # Errors
///
/// Returns a message naming the path when the upstream source cannot be
/// parsed, or when the directory or table file cannot be written.
pub fn Fn(Dir:&Path) -> Result<usize, String> {
	let Editor = PathBuf::from(crate::Layout::Default::Fn().Dependency);

	let Features =
		Editor.join("src/vs/editor/common/services/languageFeatures.ts");

	let ExtHost =
		Editor.join("src/vs/workbench/api/common/extHost.api.impl.ts");

	let Model = crate::Schema::Model_Fn(&Features, &ExtHost)
		.map_err(|Cause| format!("vscode schema: {Cause}"))?;

	let Protocol_Path =
		Editor.join("src/vs/workbench/api/common/extHost.protocol.ts");

	let Protocol_Text =
		Hosted::File::Read::Fn(&Protocol_Path).map_err(|Cause| {
			format!("vscode protocol {}: {Cause}", Protocol_Path.display())
		})?;

	let Inventory = crate::Schema::Inventory::Parse::Protocol(
		&Protocol_Text,
		&Protocol_Path,
	)
	.map_err(|Cause| format!("vscode protocol inventory: {Cause}"))?;

	let Protocol =
		crate::Schema::Protocol::Parse(&Protocol_Text, &Protocol_Path)
			.map_err(|Cause| format!("vscode protocol: {Cause}"))?;

	let Dts_Path = Editor.join("src/vscode-dts/vscode.d.ts");

	let Dts_Text = Hosted::File::Read::Fn(&Dts_Path).map_err(|Cause| {
		format!("vscode dts {}: {Cause}", Dts_Path.display())
	})?;

	let Dts = crate::Schema::Inventory::Parse::Fn(&Dts_Text, &Dts_Path)
		.map_err(|Cause| format!("vscode dts inventory: {Cause}"))?;

	let API = crate::Fact::VSCodeAPI::Declared(&Model);

	let Types = crate::Fact::Schemas::Declared(&Model.Types);

	let Proxies = crate::Fact::Proxies::Declared(&Protocol);

	let Table = Protocol_Table { Protocol, Inventory, Proxies };

	std::fs::create_dir_all(Dir)
		.map_err(|Cause| format!("fact tree dir {}: {Cause}", Dir.display()))?;

	Write(Dir, "vscode-schema.json", &Model)?;

	Write(Dir, "vscode-api.json", &API)?;

	Write(Dir, "vscode-protocol.json", &Table)?;

	Write(Dir, "vscode-types.json", &Types)?;

	Write(Dir, "vscode-dts.json", &Dts)?;

	Ok(5)
}

/// Write one pretty-printed JSON table into `Dir`.
fn Write<Data:serde::Serialize>(
	Dir:&Path,

	Name:&str,

	Value:&Data,
) -> Result<(), String> {
	let Out = Dir.join(Name);

	std::fs::write(
		&Out,
		serde_json::to_string_pretty(Value)
			.map_err(|Cause| format!("fact tree {}: {Cause}", Out.display()))?,
	)
	.map_err(|Cause| format!("fact tree write {}: {Cause}", Out.display()))?;

	Ok(())
}
