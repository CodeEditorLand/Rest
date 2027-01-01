//! # Fact::Upstream::EffectClaims::Fn: canonical Land policy claim derivation
//!
//! ## Contract
//!
//! - `Fn(<domains dir>, <channel file>) -> Result<Vec<Row::ContractRowRow>,
//!   String>`: delegates to the canonical Land wire/domain-policy owner
//!   `Fact::Upstream::EffectClaimPolicy::Derive::Fn`; this leaf no longer scans
//!   Mountain source itself and never reads a previous
//!   `Store::Upstream::EffectClaim` row.
//! - Refuses an unreadable domain directory, leaf/legacy module, constructor
//!   directory or channel file, and an unparseable leaf/legacy module or
//!   channel file with `Err`; a module without its predicate function is
//!   skipped.
//!
//! ## Limits
//!
//! - Thin delegation only; the policy facts and their derivation live in
//!   `EffectClaimPolicy`.

/// Derive every Land policy domain's current claim rows through the canonical
/// policy owner.
///
/// # Errors
///
/// Returns a message when the domain directory, a leaf or legacy domain source,
/// a constructor file or the channel file cannot be read, or when a leaf or
/// legacy domain source or the channel file does not parse.
pub fn Fn(
	Domains: &Path,

	Channel: &Path,
) -> Result<Vec<Row::ContractRowRow>, String> {
	super::super::EffectClaimPolicy::Derive::Fn(Domains, Channel)
}

use std::path::Path;

use super::Contract::Row;
