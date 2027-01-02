//! # Fact::Upstream::Contribution::Projection::Row::Command: one command gateway descriptor row
//!
//! ## Contract
//!
//! - `Struct`: one command gateway descriptor row; fields carry the typed
//!   values named by the original row contract.
//!
//! ## Limits
//!
//! - Data declaration only; folding, classification and rendering live in
//!   sibling leaves.

/// One command gateway descriptor row: id, handler key, argument contract,
/// enablement, contribution references and source owner.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, serde::Serialize,
)]
pub struct Struct {
	pub ID: String,

	/// Merged runtime side of every registration row: `both` when a common
	/// row or both a browser and a node row exists, else `browser`/`node`/
	/// `unknown`.
	pub Side: String,

	pub Derivation: String,

	/// Every derivation that produced a registration row for this command
	/// (sorted, unique): `oxc:registerCommand`, `oxc:APICommand` (public
	/// ext-host API command), `oxc:APICommandTarget` (the renderer target the
	/// API command awaits), action and keybinding derivations.
	pub Derivations: Vec<String>,

	/// Handler key that serves the command: the route handler name, `Relay`
	/// for workbench-internal `_workbench.*` commands owned by Sky, or empty
	/// when no Mountain-side handler key exists.
	pub Handler_Key: String,

	/// Argument contract key validated before a native handler runs; equals
	/// the route handler key and is empty when there is no local contract.
	pub Arguments: String,

	/// Whether a `Store::Contract::Route` row backs the command.
	pub Routed: bool,

	/// Execution owner derived from the typed facts: `StockRenderer`,
	/// `Mountain`, `ExtHost` or `Disabled` (the route owner stays in
	/// `Route_Owner`).
	pub Owner: String,

	pub Capability: String,

	pub State: String,

	/// Dispatch class derived from the route / API role / manifest / module
	/// facts: `Native`, `Relay`, `ForwardRenderer`, `AwaitedRenderer`,
	/// `ExtHostProxy`, `Disabled` or `Discard`.
	pub Dispatch: String,

	/// Whether the command returns a reply the caller awaits: `Reply` or
	/// `None`.
	pub Reply: String,

	/// Source classification: `Route`, `Extension`, `ExtHostAPI`, `Workbench`
	/// or `Reference`.
	pub Source: String,

	/// Typed reason for a `Disabled` dispatch; empty otherwise.
	pub Reason: String,

	/// Route owner provenance (`Mountain`/`Sky`); empty when not routed.
	pub Route_Owner: String,

	/// Primary source owner: first manifest owner, else route owner, else
	/// `source` for source-scanned commands.
	pub Source_Owner: String,

	pub Modules: Vec<String>,

	pub Manifest_Owners: Vec<String>,

	/// Unique sorted when-clause expressions attached by menus and
	/// keybindings referencing the command.
	pub Enablement: Vec<String>,

	/// Indices into `CONTRIBUTION_MENUS` for menus referencing the command.
	pub Menus: Vec<usize>,

	/// Indices into `CONTRIBUTION_KEYBINDINGS` for keybindings referencing the
	/// command.
	pub Keybindings: Vec<usize>,

	/// Indices into `CONTRIBUTION_VIEWS` for views contributed by the
	/// command's manifest owners.
	pub Views: Vec<usize>,

	pub Menu_Count: usize,

	pub Keybinding_Count: usize,

	pub Activation_Count: usize,
}
