//! # Server::Product: the product policy a live module is realised under
//!
//! ## Contract
//!
//! - `ServerProduct`: the product policy one tree (or one live module) is
//!   transformed under - `Defines` (store fold rules for the active variant),
//!   `Drag` (selectors extracted from the tree's CSS), `Disable` and
//!   `DisableUIFixes` (the gates the caller read once), and the selections
//!   resolved from the store's `Freeze` rows and the product's declared facts
//!   (`Contracts`, `Disabled`, `Configure_Selections`,
//!   `Sequential_Selections`).
//! - `Fn(Out:&Path, Disable:bool, DisableUIFixes:bool) -> Struct`: resolves the
//!   store's fold rules (`Define::Rules::Fn` with `Define::Variant::Fn`),
//!   extracts the drag selectors (`Rewrite::Shapes::Drag::Extract::Fn`), and
//!   resolves the selection families (`Resolve`): `Configure` from `Configure`
//!   rows, `Contracts` from `Substitute` rows, and the product's declared
//!   selections (`Configure::Witness::Fn`, `Disable::Witness::Fn`,
//!   `Sequential::Witness::Fn`) when no `Configure`, `Disable` or `Sequential`
//!   row is present. `Configure::Witness::Fn()` (the `editContext` flip) is the
//!   source-derived default, so the flip runs without any Freeze row; store
//!   `Configure` rows remain an optional override, not a hard dependency. When
//!   the store carries no `Substitute` row, `Contracts` is
//!   `Substitute::Contract::Registry::Realised::Fn()` (the contracts Rest ships
//!   a provider for). A missing store still resolves the declared selections
//!   and prints a note; it never falls back to `Witness` for `Contracts`. After
//!   `Resolve`, the opt-in (`LAND_CONTRIBUTION_DCE`) contribution liveness pass
//!   (`Disable::Liveness::Fn(Out, &Resolved.Disabled)`) appends only the High
//!   workbench-module candidates its compiled-tree guard proves unimported and
//!   unreferenced; with the variable unset it returns nothing and prints
//!   nothing, so `Disabled` is exactly the witness/store selection.
//! - `Policy(&self) -> Apply::Policy::ApplyPolicy<'_>`: the whole-tree policy
//!   `Apply::Configured::Fn` takes, carrying the resolved selections.
//! - `Realize(&self, Module:&str, Text:&str) -> Realize::Outcome::Enum`: runs
//!   `Realize::Fn::Fn` on one module with the same policy and resolved
//!   selections (`MapExists: false`, `Bundled: self.Bundled`).
//! - `Configured(&self, Out:&Path) -> Apply::Report::Struct`: the whole-tree
//!   walk with `Policy`.
//! - `MUST` be the one owner of the policy: `Server::Run::Fn::Fn` and the live
//!   watch both build it here, so a gate, fold rule or selection cannot differ
//!   between a tree build and a watched module.
//! - `MUST NOT` use `Witness()` for `Contracts`: a family with no store row
//!   resolves from the declared contract registry or stays empty.
//!
//! ## Limits
//!
//! - Extracts drag selectors from `Out` on every call; it does not cache them.
//! - `Realize` does not consult a `.map` sibling (`MapExists: false`).
//! - A `Disable` row names the module in `Target`, the subject in `Key` and the
//!   subject kind (`Capability` or `Contribution`) in `Value`; a `Disable` row
//!   may also swap `Key` and `Value`. A `Sequential` row names the module in
//!   `Target`, the entry in `Key` and any JSON literal in `Value` as the
//!   selection marker. A row of either kind supersedes the corresponding
//!   declared witness. The Store `Freeze` schema (outside this element) must
//!   admit both kinds before such rows can be written; until then the families
//!   resolve from the declared witnesses.
//! - A `Configure` row fills `Selection` only as far as its fields go: `Key`
//!   names the property, `Target` names the module (`.js` appended when absent,
//!   `vs/` kept), and `Value`'s JSON literal type supplies the registration
//!   shape (`true`/`false` -> `Boolean`, a JSON string -> `Schema`); any other
//!   JSON type is skipped with a printed note. The row's value is shape
//!   evidence only: `Configure` flips to fixed constants, so a selection
//!   carries no desired value. When no valid `Configure` row is present (or the
//!   store is missing or unreadable), `Configure` resolves from the declared
//!   `Configure::Witness::Fn()`; the store's Freeze path is optional.
//! - A `Substitute` row is resolved against
//!   `Substitute::Contract::Registry::Registry::Fn`: `Target` names the
//!   original module, `Key` names the service token or contract identity, and a
//!   string `Value` names a registered provider module; an object `Value` may
//!   carry `providerModule`, `exports`, `includeDefault`, `identity` and
//!   `surface`. A row that names no registered contract is skipped with a
//!   printed note.
//! - The whole-tree `Apply` pass is restricted to `telemetryService`: the
//!   update contracts are registration surfaces (not materialisable) and
//!   `Substitute::Install` places the gallery provider beside a copied upstream
//!   module whose marker is load-bearing, so re-materialising that original
//!   would let the next install copy the re-export over the native copy.
//!   `Substitute::Install` remains the owner of the update and gallery provider
//!   placement. An explicit `Substitute` Freeze row lifts this default
//!   restriction (the row is the product's decision). No store reader exists
//!   for service tokens; the token list is the product's declared decision.
//!
//! Because: a gate, fold rule or selection is one product fact, and a tree
//! build and a watched module must not disagree about it.

#[path = "Product/Resolved.rs"]
pub mod Resolved;

#[path = "Product/Fn.rs"]
pub mod Fn;

#[path = "Product/Default_Contracts.rs"]
pub mod Default_Contracts;

#[path = "Product/Services.rs"]
pub mod Services;

#[path = "Product/Resolve.rs"]
pub mod Resolve;

#[path = "Product/Disable_Row.rs"]
pub mod Disable_Row;

#[path = "Product/Sequential_Row.rs"]
pub mod Sequential_Row;

#[path = "Product/Freeze_Contract.rs"]
pub mod Freeze_Contract;

#[path = "Product/Applied_Services.rs"]
pub mod Applied_Services;

#[path = "Product/Policy.rs"]
pub mod Policy;

#[path = "Product/Realize.rs"]
pub mod Realize;

#[path = "Product/Configured.rs"]
pub mod Configured;

/// The product policy one tree (or one live module) is transformed under.
pub struct ServerProduct {
	/// Whether the product is bundled; a bundled product keeps its static
	/// import graph so the bundler can extract and deduplicate it.
	pub Bundled: bool,

	/// The store's fold rules for the active variant.
	pub Defines: Vec<Define::Rule::DefineRuleRow>,

	/// The drag/no-drag selectors extracted from the tree's CSS.
	pub Drag: Rewrite::Shapes::Drag::Selectors::DragSelectors,

	/// The master `Disable` gate: true skips every payload and transform.
	pub Disable: bool,

	/// The `DisableUIFixes` gate: true skips the UI/rendering payloads.
	pub DisableUIFixes: bool,

	/// The substitution contracts the store and the declared registry
	/// resolved.
	pub Contracts: Vec<Substitute::Type::Substitution::TypeSubstitution>,

	/// The disabled subjects the product declared.
	pub Disabled: Vec<Disable::Selection::DisableSelectionRow>,

	/// The configuration selections the store's `Configure` rows resolved, or
	/// `Configure::Witness::Fn()` when the store carries no valid `Configure`
	/// row.
	pub Configure_Selections: Vec<Configure::Selection::ConfigureSelection>,

	/// The sequential entries the product declared.
	pub Sequential_Selections:
		Vec<Sequential::Selection::SequentialSelectionRow>,
}

use std::path::Path;

use crate::{
	Apply,
	Configure,
	Define,
	Disable,
	Rewrite,
	Sequential,
	Substitute,
};
