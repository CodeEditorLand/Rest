//! # Fact::Upstream::VSCodeSchema::Fn: derive the VS Code schema and publish typed rows
//!
//! ## Contract
//!
//! - `Derive() -> Result<Prepared, String>`: derives the VS Code schema model
//!   through `crate::Schema::Operation::Model_Fn::Fn`, parses the protocol and
//!   `vscode.d.ts` sources and returns the pure prepared inputs (no store or
//!   file write).
//! - `Publish(<Store>, <Prepared>) -> Result<usize, String>`: publishes every
//!   derived row as a typed `Store::Upstream::VSCode*` family in
//!   `Target/Knowledge.redb` inside one `Store::Shard::Publish::Fn(Upstream)`
//!   transaction and emits the typed Mountain compile-time projection; returns
//!   the number of rows published.
//! - `Fn(<Store>) -> Result<usize, String>`: `Derive` followed by `Publish`.
//! - `MUST` compute the Editor root from
//!   `crate::Fact::Upstream::Identity::Resolve_Path` (the registered
//!   `LAND_VSCODE_SOURCE` override or the pinned default), never from a
//!   hard-coded checkout path or a version assumption.
//! - Refuses a parse failure, a repeated row key or an unwritable store or
//!   projection file as `Err` naming the cause.
//! - `Prepared::Surface_Rows()` wraps parsed API rows as typed
//!   `Container<InventoryKind>` rows and `Prepared::Surface_Descriptors()`
//!   projects them to typed `SurfaceDescriptor` (`Container<SurfaceKind>`)
//!   rows.
//!
//! ## Limits
//!
//! - Does not sort or validate the model; rows are stored as parsed.

/// Pure prepared inputs of the VS Code schema side pass.
pub struct Prepared {
	Model: crate::Schema::Shape::Model::ShapeModelRow,

	Protocol: crate::Schema::Protocol::SchemaProtocolRow,

	Inventory: crate::Schema::Inventory::Protocol::InventoryProtocol,

	Dts: crate::Schema::Inventory::Dts::InventoryDts,

	API: Vec<Store::Inventory::Surface::Type>,

	Types: Vec<Store::Contract::Schema::Type>,

	Proxies: Vec<Store::Contract::Proxy::Type>,
}

/// Derive the VS Code schema inputs without touching the store or files.
///
/// # Errors
///
/// Returns a message when the upstream source cannot be parsed.
pub fn Derive() -> Result<Prepared, String> {
	let Editor = crate::Fact::Upstream::Identity::Resolve_Path(
		&crate::Fact::Manifest::Land_Root(),
	);

	let Features =
		Editor.join("src/vs/editor/common/services/languageFeatures.ts");

	let ExtHost =
		Editor.join("src/vs/workbench/api/common/extHost.api.impl.ts");

	let Model = R!((crate::Schema::Operation::Model_Fn::Fn(&Features, &ExtHost)) |> Context("vscode schema"))?;

	let Protocol_Path =
		Editor.join("src/vs/workbench/api/common/extHost.protocol.ts");

	let Protocol_Text =
		Hosted::File::Reads::Read::Fn(&Protocol_Path).map_err(|Cause| {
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

	let Dts_Text = Hosted::File::Reads::Read::Fn(&Dts_Path).map_err(|Cause| {
		format!("vscode dts {}: {Cause}", Dts_Path.display())
	})?;

	let Dts = R!((crate::Schema::Inventory::Parse::Fn(&Dts_Text, &Dts_Path)) |> Context("vscode dts inventory"))?;

	let API = crate::Fact::Surface::VSCodeAPI::Declared::Fn(&Model);

	let Types = crate::Fact::Declaration::Schemas::Declared::Fn(&Model.Types);

	let Proxies = crate::Fact::Declaration::Proxies::Declared::Fn(&Protocol);

	Ok(Prepared { Model, Protocol, Inventory, Dts, API, Types, Proxies })
}

impl Prepared {
	/// Wraps the parsed VS Code API surface rows as typed
	/// `Container<InventoryKind>` rows.
	pub fn Surface_Rows(
		&self,
	) -> Vec<Common::Surface::Inventory::InventoryRow> {
		Common::Surface::Inventory::Rows(
			&crate::Fact::Surface::Schema::Convert(&self.API),
		)
	}

	/// Projects the parsed VS Code API surface rows to typed SurfaceDescriptor
	/// containers.
	pub fn Surface_Descriptors(
		&self,
	) -> Vec<Common::Notice::SurfaceDescriptor> {
		Common::Surface::Inventory::Descriptors(
			&crate::Fact::Surface::Schema::Convert(&self.API),
		)
	}

	/// Projects the parsed VS Code API surface rows to typed inventory
	/// Containers and SurfaceDescriptor Containers in one fused pass.
	pub fn Surface_Projection(
		&self,
	) -> (
		Vec<Common::Surface::Inventory::InventoryRow>,
		Vec<Common::Notice::SurfaceDescriptor>,
	) {
		Common::Surface::Inventory::Rows_And_Descriptors(
			&crate::Fact::Surface::Schema::Convert(&self.API),
		)
	}

	/// Counts the parsed schema model outputs `(types, proxies, api_surfaces)`.
	pub fn Parsed_Counts(&self) -> (usize, usize, usize) {
		(self.Types.len(), self.Proxies.len(), self.API.len())
	}
}

/// Publish one prepared VS Code schema into `<Store>`.
///
/// # Errors
///
/// Returns a message when a row key repeats, the store cannot be written or a
/// projection file cannot be written.
pub fn Publish(
	Store_Path: &Path,

	Prepared: &Prepared,
) -> Result<usize, String> {
	Write::Publish(
		Store_Path,
		&Prepared.Model,
		&Prepared.Protocol,
		&Prepared.Inventory,
		&Prepared.Dts,
		&Prepared.API,
		&Prepared.Types,
		&Prepared.Proxies,
	)
}

/// Derive the VS Code schema and publish the typed facts into `<Store>`.
///
/// # Errors
///
/// Returns a message when the upstream source cannot be parsed, a row key
/// repeats, or the store or projection file cannot be written.
pub fn Fn(Store_Path: &Path) -> Result<usize, String> {
	let Prepared = Derive()?;

	Publish(Store_Path, &Prepared)
}

use std::path::{Path, PathBuf};

use super::Write;
