//! # Fact::Upstream::EffectClaims::Resolves: whether an exact claim names a channel wire
//!
//! ## Contract
//!
//! - `Fn(&BBTreeSet, <Claim>) -> bool`: `true` when the normalised claim is in
//!   the wire set directly, or when the wire set contains a wire with the same
//!   `:suffix` and a prefix compatible with the claim's domain prefix: equal,
//!   plural (`command` vs `commands`, `task` vs `tasks`, `workspace` vs
//!   `workspaces`), or a prefix of one another (`auth` in `authentication`,
//!   `file` in `filesystem`). No hand alias table exists: the wire set (the
//!   channel vocabulary) is the only authority.
//! - `MUST` match the claim as given when it is in the set, before any prefix
//!   compatibility substitution (mechanism: the direct `contains` check).
//! - `MUST` require the suffix after the first `:` to be identical; a prefix
//!   relation alone never resolves a different member.
//!
//! ## Limits
//!
//! - Compares whole strings and the first `:` segment only; a claim whose
//!   domain prefix is unrelated to every wire prefix reports `false`.
//! - A plural/prefix relation needs at least three characters on the shorter
//!   side (except exact equality) so one- or two-letter domains do not match
//!   unrelated prefixes.
//!
//! Because: upstream domains spell a prefix differently from the channel wire
//! (`Authentication` vs `auth`, `Command` vs `commands`); deriving
//! compatibility from the wire vocabulary removes the hand-maintained alias
//! list while keeping every old and new VS Code version's wires authoritative.

/// Whether a normalised exact claim names a channel wire, directly or through
/// wire-derived prefix compatibility.
pub fn Fn(Wires: &BBTreeSet<String>, Claim: &str) -> bool {
	if Wires.contains(Claim) {
		return true;
	}

	let Some((Domain, Suffix)) = Claim.split_once(':') else {
		return false;
	};

	if Domain.is_empty() || Suffix.is_empty() {
		return false;
	}

	for Wire in Wires {
		let Some((Wire_Prefix, Wire_Suffix)) = Wire.split_once(':') else {
			continue;
		};

		if Wire_Suffix != Suffix || Wire_Prefix.is_empty() {
			continue;
		}

		if Compatible(Domain, Wire_Prefix) {
			return true;
		}
	}

	false
}

/// Whether a claim domain prefix is compatible with a wire prefix.
fn Compatible(Domain: &str, Wire_Prefix: &str) -> bool {
	if Domain == Wire_Prefix {
		return true;
	}

	if Domain.len() >= 3
		&& Wire_Prefix.len() == Domain.len() + 1
		&& Wire_Prefix.starts_with(Domain)
		&& Wire_Prefix.ends_with('s')
	{
		return true;
	}

	Wire_Prefix.len() >= 3 && Domain.starts_with(Wire_Prefix)
}

use bbtree::unsync::BBTreeSet;
