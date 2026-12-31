//! # Fact::Upstream::EffectClaims::Prune: drop retired exact claims from committed rows
//!
//! ## Contract
//!
//! - `Fn(<claims>, <arms>) -> Vec<(String, &'static str)>`: keeps every
//!   generated claim in its original order except an `Exact` claim whose method
//!   is not one of the current literal `CreateEffect` arms. `Prefix`, `Suffix`
//!   and `Gate` rows are always kept because literal arms cannot express them.
//! - `Append(<claims>, <arms>) -> Vec<(String, &'static str)>`: the single owner
//!   for adding current constructor arms: every arm that is not already an
//!   `Exact` claim is appended as `(Arm, "Exact")` in arm order, without
//!   duplicating an existing Exact row. `Fn.rs` calls `Fn` (delegated domains)
//!   or `Forms` (literal predicates) and then `Append` for both leaf-directory
//!   and legacy domains, so a warm store prunes retired exact claims and gains
//!   newly added `CreateEffect` arms as Exact on the same reflection.
//! - `MUST NOT` author arms: the arms come from `CurrentArms`/`Arms` reflection
//!   of the domain's own `CreateEffect.rs`; this module only prunes and merges.
//!
//! ## Limits
//!
//! - `Fn` alone never grows the table; growth happens only through `Append`.
//! - Compares method strings literally; the arm reader already decoded the
//!   string literals.
//!
//! Because: a domain whose predicate delegates to the generated `Claims`
//! table reads that table back during reflection; without pruning, a method
//! whose `CreateEffect` arm was retired would stay claimed forever.

/// Drop every exact claim whose method is absent from the current arms.
pub fn Fn(
	Claims:Vec<(String, &'static str)>,

	Arms:&[String],
) -> Vec<(String, &'static str)> {
	Claims
		.into_iter()
		.filter(|(Method, Kind)| {
			*Kind != "Exact" || Arms.iter().any(|Each| Each == Method)
		})
		.collect()
}

/// Append every current arm that is not already an exact claim as `Exact`.
pub fn Append(
	mut Claims:Vec<(String, &'static str)>,

	Arms:&[String],
) -> Vec<(String, &'static str)> {
	for Arm in Arms {
		if !Claims
			.iter()
			.any(|(Method, Kind)| *Kind == "Exact" && *Method == *Arm)
		{
			Claims.push((Arm.clone(), "Exact"));
		}
	}

	Claims
}
