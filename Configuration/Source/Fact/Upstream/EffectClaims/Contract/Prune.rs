//! # Fact::Upstream::EffectClaims::Prune: drop retired exact claims from committed rows
//!
//! ## Contract
//!
//! - `Fn(<claims>, <arms>) -> Vec<(String, &'static str)>`: keeps every
//!   generated claim in its original order except an `Exact` claim whose method
//!   is not one of the current literal `CreateEffect` arms. `Prefix`, `Suffix`
//!   and `Gate` rows are always kept because literal arms cannot express them.
//! - `MUST` treat the current arms as the authority for exact claims only by
//!   removal: an arm absent from `<claims>` is not added, so this pass never
//!   grows the committed table.
//!
//! ## Limits
//!
//! - Does not add a claim for an arm the committed rows never listed.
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
