//! # Fact::EffectClaims::Row: one claimed method reflected
//!
//! ## Contract
//!
//! - `Struct`: `{ Domain, Method, Kind, Known }` where `Kind` is `Exact`
//!   (match arm or `==`), `Prefix` (`starts_with`), `Suffix` (`ends_with`) or
//!   `Gate` (a domain whose predicate carries no literal), and `Known` is true
//!   when an `Exact` method matches a channel wire.
//! - `MUST` carry the domain module name on every row (mechanism: `Domain`).
//!
//! ## Limits
//!
//! - `Kind` is a plain string, not an enum; an unknown spelling is not
//!   rejected at construction.

/// One claimed method, with its domain and how the domain matches it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// The domain module name (e.g. `Clipboard`).
	pub Domain:String,

	/// The method or prefix the domain claims.
	pub Method:String,

	/// `Exact`, `Prefix`, `Suffix` or `Gate`.
	pub Kind:String,

	/// Whether an `Exact` method resolves to a wire in `Common::IPC::Channel`.
	pub Known:bool,
}
