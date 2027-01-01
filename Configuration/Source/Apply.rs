//! # Apply: one root, every substitution that owns a module in it
//!
//! ## Contract
//!
//! - `Fn::Fn(&Path, &[Substitute::Type::Substitution::TypeSubstitution]) ->
//!   Report::ApplyReportRow`: applies every moved family under `Root` with `Bundled =
//!   false` and no product policy.
//! - `Policy::ApplyPolicy<'a>`: the product policy one run holds constant across
//!   every module (`Contracts`, `Bundled`, `Disable`, `Configure`, `Defines`,
//!   `Sequential`, `Services`).
//! - `Policy::New::Empty() -> Self`: the additive set only, no contracts.
//! - `Configured::Fn(&Path, &Policy::ApplyPolicy) -> Report::ApplyReportRow`: walks `Root`,
//!   selects source modules (`.js`, `.mjs`, `.cjs`, `.ts`, `.tsx`, `.jsx`),
//!   realises each through `Realize::Fn::Fn` in parallel, and writes a module
//!   only when its bytes differ.
//! - `MUST` leave a module no contract owns (`NotOwned`) unwritten, and `MUST`
//!   NOT rewrite a module whose materialised text equals its current bytes.
//! - `MUST` record a selected contract that matched no module in
//!   `Report::ApplyReportRow.Refused` rather than reporting a quiet zero.
//! - `Fold::Fn(&Path, &[Define::Rule::Struct]) -> Report::ApplyReportRow`: applies the
//!   fold rules to every `.js` module under `Root`; returns an empty report
//!   when `Defines` is empty.
//! - `Defines::Fn(&Path) -> Report::ApplyReportRow`: resolves the store's fold rules
//!   for the active variant and folds every module under `Root`.
//! - Refuses a walk, read, write or define error, an ambiguous contract set,
//!   and a contract that cannot materialise, with the reason in
//!   `Report::ApplyReportRow.Refused` (mechanism: `Realize::Outcome::Enum` match and
//!   `Result` errors recorded as `Refusal::ApplyRefusal`).
//!
//! ## Limits
//!
//! - It does not run the full product policy through `Fn`; `Fn::Fn` is the
//!   unbundled, contract-only path.
//! - The walk is depth-first and sequential; realisation is parallel but folded
//!   in walk order, so the report order is deterministic.
//! - `Fold::Fn` skips non-`.js` files and does not parse them.

/// One contract that could not be realised.
pub mod Refusal;

/// What one run realised.
pub mod Report;

/// Apply every moved family to every source module under `Root`, unbundled.
pub mod Fn;

/// The product policy one apply run holds constant across every module.
pub mod Policy;

/// Apply every moved family with an explicit representation policy.
pub mod Configured;

/// Whether a file is a source module rather than a binary artifact.
pub mod Source;

/// Apply only the store's fold rules to every JavaScript module under `Root`.
pub mod Fold;

/// Resolve the store's fold rules for the active variant and fold every
/// module under `Root`.
pub mod Defines;
