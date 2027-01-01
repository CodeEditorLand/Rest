//! # Policy: authority for the operations that weaken a trust boundary
//!
//! ## Contract
//!
//! - `Sensitive::Fn() -> Vec<&'static str>`: the operations that weaken a trust
//!   boundary.
//! - `Ordinary::Fn() -> Vec<&'static str>`: the operations Rest realises that
//!   are not security interventions.
//! - `Review::Fn(Operation: &str) -> Decision::PolicyDecisionEnum`: classifies
//!   one operation as `Allow`, `Refuse` or `Unknown`.
//! - `Permit::Fn(Operation: &str, Grants: &[Grant::PolicyGrant]) ->
//!   Decision::PolicyDecisionEnum`: allows an ordinary operation; for a
//!   sensitive one requires a grant whose `Operation` matches and whose
//!   `Target` and `Scope` are non-empty after trimming; treats `Unknown` as
//!   `Refuse`.
//! - `MUST NOT` treat an absent classification as permission (mechanism:
//!   `Decision::Unknown` arm returns `Refuse`).
//! - Refuses a sensitive operation without a matching grant as `Refuse`
//!   (mechanism: `match`/`any` over `Grants`).
//! - Refuses a grant with an empty target or scope: it authorises nothing
//!   (mechanism: `trim().is_empty()` check).
//!
//! ## Limits
//!
//! - `Permit` does not check that a grant's `Target` or `Scope` names the
//!   actual operation's target; it checks only that they are non-empty.
//! - A matching grant is a guard, not a qualification: it says the caller asked
//!   for the operation, not that the resulting boundary is safe.
//!
//! Because: a grant names the operation, target and scope, so authority is a
//! record rather than any non-empty string.

/// What a caller may do with one operation.
pub mod Decision;

/// One statement of authority: this operation, on this target, in this scope.
pub mod Grant;

/// The operations that weaken a trust boundary.
pub mod Sensitive;

/// The operations Rest realises that are not security interventions.
pub mod Ordinary;

/// Classify one operation.
pub mod Review;

/// Whether the grants authorise one operation.
pub mod Permit;

/// The authored Rest policy tables (built-in omissions, prune/platform lists,
/// reach topics, lean deltas, telemetry rewrites, webview edits, entry-source
/// overrides, product replacements, server tokens/exclusions, disabled payloads
/// and rewrite-owned modules) projected as `Common::Notice::Kind` +
/// `Container<Subject>` rows.
pub mod Schema;
