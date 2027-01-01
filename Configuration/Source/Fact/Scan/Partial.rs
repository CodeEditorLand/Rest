//! # Fact::Scan::Partial: what one file contributed to the pass
//!
//! ## Contract
//!
//! - `ScanPartial`: every record each collector produced from one parsed file,
//!   the service references, mined motif hits, matcher counts, module name and
//!   the `Scanned`/`Skipped` flags.
//! - `MUST` set `Module` to the root-relative path before any collector runs,
//!   so an early skip still names its file (mechanism: `Collect::Fn`
//!   assignment).
//! - Refuses a second coverage counter: `Scanned` and `Skipped` are one flag
//!   per file (1 or 0), summed by `Merge::Fn` (mechanism: field shape).
//!
//! ## Limits
//!
//! - Declaration of the per-file value only; `Collect` populates it and `Merge`
//!   folds it.
//! - `References` stores `(name, module)` pairs, not deduplicated.
//!
//! Because: the scan is parallel per file and merged in walk order; one value
//! per file keeps the merge a plain fold and preserves sequential order.

/// What one file contributed to the pass.
///
/// The value is the payload of one contribution cache record: every field
/// round-trips through serde so a warm scan can reuse it without parsing.
#[derive(Default, Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct ScanPartial {
	/// Service declarations found in the file.
	pub Services: Vec<Store::Contract::Service::Type>,

	/// Channel declarations found in the file.
	pub Channels: Vec<Store::Contract::Channel::Type>,

	/// Declaration schemas found in the file.
	pub Schemas: Vec<Store::Contract::Schema::Type>,

	/// Proxy interfaces found in the file.
	pub Proxies: Vec<Store::Contract::Proxy::Type>,

	/// Condition expressions found in the file.
	pub Conditions: Vec<Store::Contract::Condition::Type>,

	/// Command ids found in the file.
	pub Commands: Vec<Store::Contract::Command::Type>,

	/// Keybinding rows found in the file.
	pub Keybindings: Vec<Store::Inventory::Keybinding::Type>,

	/// Extension point ids found in the file.
	pub ExtensionPoints: Vec<Store::Interface::ExtensionPoint::Type>,

	/// Menu rows found in the file.
	pub Menus: Vec<Store::Inventory::Menu::Type>,

	/// State family enums found in the file.
	pub StateFamilies: Vec<Store::Lifecycle::StateFamily::Type>,

	/// Event members found in the file.
	pub Events: Vec<Store::Lifecycle::Event::Type>,

	/// Surface rows derived from the file.
	pub Surfaces: Vec<Store::Inventory::Surface::Type>,

	/// Prompt and agent source folders declared by the pointer file.
	pub PromptLocations: Vec<Common::Agent::Directory::Type::Row::TypeRowRow>,

	/// Upstream exported constants reflected from the pointer files.
	pub Constants: Vec<crate::Fact::Upstream::Constants::Row::ConstantsRowRow>,

	/// Mined call motif hits from the file.
	pub Mined: Vec<crate::Fact::Analysis::Mine::Hit::MineHitRow>,

	/// Hit counts per `FactKind` id.
	pub Matched: bbtree::unsync::BBTreeMap<String, usize>,

	/// The root-relative path of the file.
	pub Module: String,

	/// Service symbol references as `(name, module)` pairs.
	pub References: Vec<(String, String)>,

	/// 1 when the file was read and parsed, else 0.
	pub Scanned: usize,

	/// 1 when the file was skipped, else 0.
	pub Skipped: usize,
}
