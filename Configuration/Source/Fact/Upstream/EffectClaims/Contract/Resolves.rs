//! # Fact::Upstream::EffectClaims::Resolves: whether an exact claim names a channel wire
//!
//! ## Contract
//!
//! - `Fn(&BTreeSet, <Claim>) -> bool`: `true` when the normalised claim is in
//!   the wire set, directly or after substituting one `Alias::Const` domain
//!   prefix for its wire prefix.
//! - `MUST` match the claim as given when it is in the set, before any alias
//!   substitution (mechanism: the direct `contains` check).
//!
//! ## Limits
//!
//! - Compares whole strings only; a claim that differs beyond its prefix alias
//!   reports `false`.
//! - Reads the first matching alias only; prefixes are matched in order.

/// Whether a normalised exact claim names a channel wire, directly or through
/// the authored domain-prefix alias map.
pub fn Fn(Wires:&BTreeSet<String>, Claim:&str) -> bool {

	if Wires.contains(Claim) {
		return true;
	}

	for (From, To) in super::Alias::Const {
		if let Some(Rest) = Claim.strip_prefix(From) {
			if Wires.contains(&format!("{To}{Rest}")) {
				return true;
			}
		}
	}

	false
}

use std::collections::BTreeSet;
