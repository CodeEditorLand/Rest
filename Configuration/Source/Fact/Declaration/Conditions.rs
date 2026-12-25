//! # Fact::Declaration::Conditions: the host conditions the source asks about
//!
//! ## Contract
//!
//! - `From(<Text>, &Program) -> Vec<Store::Contract::Condition::Type>`: records
//!   every `isWindows`, `isMacintosh`, `isLinux`, `isWeb`, `isNative`
//!   identifier reference and `process.platform` member read, with `Kind`,
//!   `Expression` and `Line`.
//! - `MUST` record the condition kind as both `Kind` and `Expression`
//!   (mechanism: `Push`).
//! - Refuses a condition on a computed or dynamic platform lookup: it is not
//!   recorded as a known kind (mechanism: `match`/`StaticMemberExpression`).
//!
//! ## Limits
//!
//! - `Module`, `Side` and `SourceSha256` are left empty; only `Kind`,
//!   `Expression`, `Line` and `Derivation` are filled.
//! - Parse failures are the caller's (`Fact::Scan`) responsibility.
//!
//! Because: a variant build may only keep what its host can reach, so the
//! condition sites are the evidence for what is reachable and what is pruned.

pub mod Collector;

pub mod From;

pub mod Kinds;
