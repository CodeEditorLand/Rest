//! # Fact::Upstream::VSCodeSchema::Fn: derive the VS Code schema and declared tables
//!
//! ## Contract
//!
//! - `Fn(<Dir>) -> Result<usize, String>`: derives the VS Code schema model
//!   through `crate::Schema::Operation::Model_Fn::Fn`, parses the protocol and
//!   `vscode.d.ts` sources, serializes every model as pretty JSON and writes
//!   `<Dir>/vscode-schema.json`, `<Dir>/vscode-api.json`,
//!   `<Dir>/vscode-protocol.json`, `<Dir>/vscode-types.json` and
//!   `<Dir>/vscode-dts.json`; returns the number of files written (5).
//! - `MUST` compute the Editor root from
//!   `crate::Layout::Default::Fn::Fn().Dependency`, never from a hard-coded
//!   checkout path.
//! - Refuses a parse failure or an unwritable directory/file as `Err` naming
//!   the path.
//!
//! ## Limits
//!
//! - Does not sort or validate the model; it is written as parsed.
//! - Creates the directory when absent.

/// Derive the VS Code schema and declared tables into `<Dir>`.
///
/// # Errors
///
/// Returns a message naming the path when the upstream source cannot be
/// parsed, or when the directory or table file cannot be written.
pub fn Fn(Dir:&Path) -> Result<usize, String> {
	let Editor = PathBuf::from(crate::Layout::Default::Fn::Fn().Dependency);

	let Features =
		Editor.join("src/vs/editor/common/services/languageFeatures.ts");

	let ExtHost =
		Editor.join("src/vs/workbench/api/common/extHost.api.impl.ts");

	let Model =
		crate::Schema::Operation::Model_Fn::Fn(&Features, &ExtHost)
			.map_err(|Cause| format!("vscode schema: {Cause}"))?;

	let Protocol_Path =
		Editor.join("src/vs/workbench/api/common/extHost.protocol.ts");

	let Protocol_Text =
		Hosted::File::Read::Fn(&Protocol_Path).map_err(|Cause| {
			format!("vscode protocol {}: {Cause}", Protocol_Path.display())
		})?;

	let Inventory =
		crate::Schema::Inventory::Parse::Protocol::Fn(
			&Protocol_Text,
			&Protocol_Path,
		)
		.map_err(|Cause| format!("vscode protocol inventory: {Cause}"))?;

	let Protocol =
		crate::Schema::Protocol::Parse::Parse::Fn(&Protocol_Text, &Protocol_Path)
			.map_err(|Cause| format!("vscode protocol: {Cause}"))?;

	let Dts_Path = Editor.join("src/vscode-dts/vscode.d.ts");

	let Dts_Text = Hosted::File::Read::Fn(&Dts_Path).map_err(|Cause| {
		format!("vscode dts {}: {Cause}", Dts_Path.display())
	})?;

	let Dts = crate::Schema::Inventory::Parse::Fn(&Dts_Text, &Dts_Path)
		.map_err(|Cause| format!("vscode dts inventory: {Cause}"))?;

	let API =
		crate::Fact::Surface::VSCodeAPI::Declared::Fn(&Model);

	let Types =
		crate::Fact::Declaration::Schemas::Declared::Fn(&Model.Types);

	let Proxies =
		crate::Fact::Declaration::Proxies::Declared::Fn(&Protocol);

	let Table = Protocol_Table { Protocol, Inventory, Proxies };

	std::fs::create_dir_all(Dir)
		.map_err(|Cause| format!("fact tree dir {}: {Cause}", Dir.display()))?;

	Write::Fn(Dir, "vscode-schema.json", &Model)?;

	Write::Fn(Dir, "vscode-api.json", &API)?;

	Write::Fn(Dir, "vscode-protocol.json", &Table)?;

	Write::Fn(Dir, "vscode-types.json", &Types)?;

	Write::Fn(Dir, "vscode-dts.json", &Dts)?;

	Ok(5)
}

use std::path::{Path, PathBuf};

use super::Protocol_Table::Struct as Protocol_Table;
use super::Write;
