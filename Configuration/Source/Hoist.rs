//! # Hoist: function declarations first, in their own scope
//!
//! ## Contract
//!
//! - `Fn::Fn(<Text>) -> Result<Outcome::HoistOutcomeEnum, Vec<String>>`: moves the module's
//!   top-level function declarations to the front, in their original order, and
//!   prepends `Marker::Const`.
//! - `Outcome::HoistOutcomeEnum::Hoisted(<Text>)`: the rewritten module; `AlreadyPresent`
//!   when `Marker::Const` is already in `<Text>`; `Absent` when there is no
//!   top-level function declaration.
//! - `MUST` preserve every declaration's bytes exactly (mechanism: `Patch`
//!   removes the spans and the originals are prepended).
//! - Refuses a parse with diagnostics by returning them as `Err` (mechanism:
//!   `Result`).
//! - Refuses a declaration span outside the source or a patch conflict as `Err`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not hoist a nested declaration: only the module body is reordered.
//! - Does not detect a second hoist beyond the literal `Marker::Const` text.
//!
//! Implementation detail: declarations are removed with `Patch` and prepended
//! in their original order, so the bytes of every declaration are preserved
//! exactly.
//!
//! Because: a bundler may reorder or wrap module bodies, and a declaration a
//! later statement relies on can end up after the call; JavaScript hoists
//! declarations until the body is copied into another scope.

/// The marker the hoisted module carries.
pub mod Marker;

/// What one hoist did.
pub mod Outcome;

/// Move the top-level function declarations to the front of the module.
pub mod Fn;
