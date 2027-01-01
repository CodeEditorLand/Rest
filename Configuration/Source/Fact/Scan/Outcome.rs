//! # Fact::Scan::Outcome: every derived record and the pass coverage
//!
//! ## Contract
//!
//! - `ScanOutcomeRow`: every derived record family plus `Matched`, `Scanned`
//!   and `Skipped` coverage counts.
//! - `MUST` keep each family's rows in the order the per-file collectors
//!   produced them (mechanism: ordered `Vec` fold in `Merge::Fn`).
//!
//! ## Limits
//!
//! - A coverage count, not a verdict: `Skipped > 0` names no cause.
//! - `Module`, `Side` and `SourceSHA256` on the rows are filled by the caller,
//!   not here.

/// Every derived record and the coverage of the pass.
pub struct ScanOutcomeRow {
	/// Declared service ids with side and dependents.
	pub Services: Vec<Store::Contract::Service::Type>,

	/// Consumers derived from the service and reference maps.
	pub Consumers: Vec<Store::Projection::Consumer::Type>,

	/// Channel ids declared by services.
	pub Channels: Vec<Store::Contract::Channel::Type>,

	/// Top-level TypeScript declaration schemas.
	pub Schemas: Vec<Store::Contract::Schema::Type>,

	/// Proxy interfaces.
	pub Proxies: Vec<Store::Contract::Proxy::Type>,

	/// Condition expressions (`when` clauses).
	pub Conditions: Vec<Store::Contract::Condition::Type>,

	/// Command ids.
	pub Commands: Vec<Store::Contract::Command::Type>,

	/// Keybinding rows matched by the generic matcher.
	pub Keybindings: Vec<Store::Inventory::Keybinding::Type>,

	/// Extension point ids.
	pub ExtensionPoints: Vec<Store::Interface::ExtensionPoint::Type>,

	/// Menu command rows.
	pub Menus: Vec<Store::Inventory::Menu::Type>,

	/// Const state enums as families.
	pub StateFamilies: Vec<Store::Lifecycle::StateFamily::Type>,

	/// `onDid*` and `onWill*` event members.
	pub Events: Vec<Store::Lifecycle::Event::Type>,

	/// IPC, extension-API, Tauri and channel surface rows.
	pub Surfaces: Vec<Store::Inventory::Surface::Type>,

	/// Mined call motifs with counts and samples.
	pub Mined: Vec<Store::Knowledge::Mined::Type>,

	/// Prompt and agent source folders the pointer file declares.
	pub PromptLocations: Vec<Common::Agent::Directory::Type::Row::TypeRowRow>,

	/// Upstream exported constants reflected from the pointer files.
	pub Constants: Vec<crate::Fact::Upstream::Constants::Row::ConstantsRowRow>,

	/// Hits per `FactKind` id (including promoted kinds): the matcher's
	/// coverage of the declared patterns.
	pub Matched: Vec<(String, usize)>,

	/// Files read, parsed and collected.
	pub Scanned: usize,

	/// Files skipped because the read or parse failed.
	pub Skipped: usize,

	/// Typed counters and phase timings of this scan (diagnostics only; never
	/// part of the committed manifest).
	pub Stats: Hosted::FactScan::Stats::FactScanStatsRow,
}
