//! # Fact::Upstream::VSCodeSchema::Protocol_Table: the declared protocol table
//!
//! ## Contract
//!
//! - `Struct`: the declared protocol table written beside `vscode-schema.json`
//!   - the full parsed `extHost.protocol.ts` model, the inventory counts and
//!   shape method/signature lists, and the declared proxy identifier rows.
//!
//! ## Limits
//!
//! - It is serialized with camelCase keys and written as parsed.

/// The declared protocol table written beside `vscode-schema.json`.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Struct {

	/// Full parsed `extHost.protocol.ts` model (channels, aliases, shapes).
	pub(super) Protocol:crate::Schema::Protocol::Struct,

	/// Inventory counts and shape method/signature lists.
	pub(super) Inventory:crate::Schema::Inventory::Protocol::Struct,

	/// Declared proxy identifier rows.
	pub(super) Proxies:Vec<Store::Contract::Proxy::Type>,
}
