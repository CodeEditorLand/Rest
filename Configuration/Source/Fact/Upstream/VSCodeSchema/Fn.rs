//! # Fact::Upstream::VSCodeSchema::Fn: derive the VS Code schema and publish typed rows
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<usize, String>`: derives the VS Code schema model
//!   through `crate::Schema::Operation::Model_Fn::Fn`, parses the protocol and
//!   `vscode.d.ts` sources, publishes every derived row as a typed
//!   `Store::Upstream::VSCode*` family in `Target/Knowledge.redb` through
//!   `Write::Publish`, and emits the typed Mountain compile-time projection;
//!   returns the number of rows published.
//! - `MUST` compute the Editor root from
//!   `crate::Layout::Default::Fn::Fn().Dependency`, never from a hard-coded
//!   checkout path.
//! - Refuses a parse failure, a repeated row key or an unwritable store or
//!   projection file as `Err` naming the cause.
//!
//! ## Limits
//!
//! - Does not sort or validate the model; rows are stored as parsed.

/// Derive the VS Code schema and publish the typed facts into `<Store>`.
///
/// # Errors
///
/// Returns a message when the upstream source cannot be parsed, a row key
/// repeats, or the store or projection file cannot be written.
pub fn Fn(Store_Path:&Path) -> Result<usize, String> {

	let Editor = PathBuf::from(crate::Layout::Default::Fn::Fn().Dependency);

	let Features =
		Editor.join("src/vs/editor/common/services/languageFeatures.ts");

	let ExtHost =
		Editor.join("src/vs/workbench/api/common/extHost.api.impl.ts");

	let Model = R!((crate::Schema::Operation::Model_Fn::Fn(&Features, &ExtHost)) |> Context("vscode schema"))?;

	let Protocol_Path =
		Editor.join("src/vs/workbench/api/common/extHost.protocol.ts");

	let Protocol_Text =
		Hosted::File::Read::Fn(&Protocol_Path).map_err(|Cause| {
			format!("vscode protocol {}: {Cause}", Protocol_Path.display())
		})?;

	let Inventory = R!((crate::Schema::Inventory::Parse::Protocol::Fn(
		&Protocol_Text,

		&Protocol_Path,
	)) |> Context("vscode protocol inventory"))?;

	let Protocol = R!((crate::Schema::Protocol::Parse::Parse::Fn(
		&Protocol_Text,

		&Protocol_Path,
	)) |> Context("vscode protocol"))?;

	let Dts_Path = Editor.join("src/vscode-dts/vscode.d.ts");

	let Dts_Text = Hosted::File::Read::Fn(&Dts_Path).map_err(|Cause| {
		format!("vscode dts {}: {Cause}", Dts_Path.display())
	})?;

	let Dts = R!((crate::Schema::Inventory::Parse::Fn(&Dts_Text, &Dts_Path)) |> Context("vscode dts inventory"))?;

	let API = crate::Fact::Surface::VSCodeAPI::Declared::Fn(&Model);

	let Types = crate::Fact::Declaration::Schemas::Declared::Fn(&Model.Types);

	let Proxies = crate::Fact::Declaration::Proxies::Declared::Fn(&Protocol);

	Write::Publish(
		Store_Path, &Model, &Protocol, &Inventory, &Dts, &API, &Types, &Proxies,
	)
}

use std::path::{Path, PathBuf};

use super::Write;
