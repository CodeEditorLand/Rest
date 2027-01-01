//! # Realize: every selected operation that applies to one module
//!
//! ## Contract
//!
//! - `Fn::Fn(Module: &str, Text: &str, Context: &Context::RealizeContextRow) ->
//!   Outcome::RealizeOutcomeEnum`: runs the replacing operations first
//!   (`Disable`, `Substitute`, `Sequential`, `Rewrite::Resource::Loader`) and
//!   otherwise composes the additive operations in fixed order over one text.
//! - `Context::RealizeContextRow`: the product selections and facts the text
//!   does not carry.
//! - `Outcome::RealizeOutcomeEnum`: `Realized(Text)`, `Unchanged`, `NotOwned`
//!   or `Refused(Reason)`.
//! - Additive operations are non-fatal per operation: a refusing pass records
//!   its reason and leaves the text from earlier passes in place (mechanism:
//!   `Refused` collects reasons while `Current` keeps the applied text). The
//!   module is `Realized` when any additive operation applied, and `Refused`
//!   (with the joined reasons) only when none applied.
//! - `MUST NOT` let two replacing operations both own a module: ambiguous
//!   contract sets are refused rather than resolved by order (mechanism:
//!   `Substitute::Select::Selection::SelectSelectionEnum::Ambiguous` ->
//!   `Refused`).
//! - Records a missing anchor in an owned additive rewrite as a refusal
//!   (mechanism: `State::Fn` with a refusal text), reported as `Refused` only
//!   when no other additive operation applied; the worker URL rewrite treats
//!   absence as a silent no-op.
//! - `Expose::Patch::Fn::Fn` runs for the three modules
//!   `Expose::Patch::Owns::Fn` accepts (`vs/workbench/browser/web.main.js`,
//!   `vs/workbench/browser/web.factory.js`,
//!   `vs/workbench/electron-browser/desktop.main.js`) only when
//!   `Context::RealizeContextRow.Skip` is false; its `Rewritten`/`Unchanged`
//!   map to applied/satisfied like the other additive passes and it never
//!   refuses.
//! - `MUST` distinguish `NotOwned` (no operation applies) from `Unchanged` (at
//!   least one owned the module and the text is already correct).
//!
//! ## Limits
//!
//! - Does not check that the resulting text parses; each operation parses what
//!   it needs.
//! - The additive sequence is fixed, so the same input always produces the same
//!   bytes; operations cannot be reordered by the caller.
//!
//! Cohesive mechanism: `Fn`, `Replacing` and `Compose` share `Context` and
//! `Outcome` and dispatch one module through the fixed operation sequence.
//!
//! Because: additive operations must compose so a module carrying several
//! shapes gets every applicable rewrite, while replacing operations leave no
//! body to edit.

/// What the caller knows that the text does not carry.
pub mod Context;

/// What one module became.
pub mod Outcome;

/// Realise one module through every operation that applies to it.
pub mod Fn;

/// The operations that replace the module rather than edit it.
pub mod Replacing;

/// The additive operations, applied in one sequence over one text.
pub mod Compose;

/// Apply one `Rewrite::Contract::Outcome::RealizeOutcomeEnum` to the compose
/// state.
pub mod State;
