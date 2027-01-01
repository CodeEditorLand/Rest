//! # Fact::Upstream::EffectClaimPolicy::Claims: the current claim rows of one policy domain
//!
//! ## Contract
//!
//! - `Fn(<domain>, <Matches block>, <arms>, <wires>) -> Vec<Row::ContractRowRow>`:
//!   takes the literal predicate forms of `Matches`, appends every current
//!   `CreateEffect` literal arm not already an `Exact` claim once, uses the
//!   `Gate` wildcard row when the domain claims nothing, and resolves each
//!   `Exact` claim against the channel wire set.
//! - `MUST` keep the claim order: predicate forms first, then current arms in
//!   constructor order; no claim is duplicated.
//! - A delegated predicate has no literal forms, so its claims come only from
//!   its current constructor arms (no previous Store row is consulted).
//!
//! ## Limits
//!
//! - `Known` is true only for an `Exact` claim that resolves to a channel wire;
//!   pattern and `Gate` rows are never `Known`.

/// Build one policy domain's current claim rows.
pub fn Fn(
	Domain:&str,

	Matches:&syn::Block,

	Arms:&[String],

	Wires:&BBTreeSet<String>,
) -> Vec<Row::ContractRowRow> {

	let mut Claims = Forms::Fn(&Matches.stmts);

	for Arm in Arms {
		if !Claims
			.iter()
			.any(|(Method, Kind)| *Kind == "Exact" && Method == Arm)

		{
			Claims.push((Arm.clone(), "Exact"));
		}
	}

	if Claims.is_empty() {
		Claims.push((String::from("*"), "Gate"));
	}

	Claims
		.into_iter()
		.map(|(Method, Kind)| {
			let Known = Kind == "Exact"
				&& Resolves::Fn(Wires, &Normalise::Fn(&Method));

			Row::ContractRowRow {
				Domain:Domain.to_string(),

				Method,

				Kind:String::from(Kind),

				Known,
			}
		})
		.collect()
}

use bbtree::unsync::BBTreeSet;

use super::super::EffectClaims::Contract::{Normalise, Resolves, Row};

use super::Source::Forms;
