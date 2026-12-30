//! # Disable: a selected capability, realised as an inert contribution
//!
//! ## Contract
//!
//! - `Subject::Enum`: what a selection is about: `Capability(<ID>)` or
//!   `Contribution(<ID>)`; the name is owned text so a store resolver can build
//!   it.
//! - `Selection::Struct`: one selected `Subject::Enum` and the owned `Module`
//!   path that realises it.
//! - `Marker::Const`: the text every disabled module contains.
//! - `Body::Const`: the inert module body that replaces a disabled module.
//! - `Witness::Fn() -> Vec<Selection::Struct>`: the declared disable-policy
//!   witness rows (the retained issue contributions and the Electron-only
//!   process explorer), kept as a differential witness rather than production
//!   policy.
//! - `Fn::Fn(&[Selection::Struct], <Module>, <Text>) -> Outcome::Enum`:
//!   disables `<Module>` when a selection names it, and answers `NotOwned`
//!   otherwise.
//! - `Retained::Fn(&Selection::Struct) -> bool`: withholds a selection whose
//!   module still registers services that outside consumers inject (the
//!   `DisabledImpact` rule); `Server::Product::Resolve` filters both the
//!   witness and store `Disable` rows through it.
//! - `Liveness::Fn(Out, Existing) -> Vec<Selection::Struct>`: the opt-in
//!   (`LAND_CONTRIBUTION_DCE`) build-time DCE pass. It reads the generated
//!   `Configuration/Generated/ContributionLiveness.rs` table emitted by
//!   `Maintain ContributionGraph Emit`, keeps every row that is not proven
//!   unused over the compiled tree (graph-kept, missing, retained,
//!   already-selected, imported or referenced) and returns only the remaining
//!   selections. Disabled by default: no selections and no log lines.
//! - `MUST` match a module on whole path segments, never on the tail of a
//!   longer name (mechanism: equality or `/{Module}` suffix).
//! - Refuses a second disable with `AlreadyDisabled` and an unselected module
//!   with `NotOwned` (mechanism: `Outcome`/`match`).
//!
//! ## Limits
//!
//! - Whole-module disabling is blunt: a contribution module that also registers
//!   commands the product uses must be narrowed to a registration removal, not
//!   selected here.
//! - `Witness::Fn` is a differential witness, not the production selection
//!   input.
//! - `Subject::Enum` and `Module` are owned `String`s so a resolver can build
//!   them; a `Disable` Freeze row resolves these selections from the store
//!   through `Server::Product::Disable_Row::Fn` (`Target` is the module and
//!   `Key`/`Value` carry the subject name and kind).
//!
//! Because: the architecture is the set of registered contributions and the
//! capabilities they require, and the module paths are a drifting projection of
//! it.

/// What a selection is about, in the architecture rather than in the tree.
pub mod Subject;

/// One selected subject and the module that currently realises it.
pub mod Selection;

/// The text every disabled module contains.
pub mod Marker;

/// The inert body that replaces a disabled module.
pub mod Body;

/// The authored disable-policy witness selections and retained suffixes.
pub mod Policy;

/// The declared disable-policy witness rows, kept as a differential witness.
pub mod Witness;

/// What one module's body should become.
pub mod Outcome;

/// Decide one module's body from the selected subjects.
pub mod Fn;

/// Whether a disable selection is withheld because outside consumers still
/// inject the services its module registers.
pub mod Retained;

/// The opt-in build-time DCE pass driven by the derived contribution liveness
/// table.
pub mod Liveness;
