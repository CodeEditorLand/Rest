//! # Fact::Upstream::EffectClaims::Patterns: the string literals one pattern names
//!
//! ## Contract
//!
//! - `Fn(&Pat) -> Vec<String>`: every string literal a pattern names, in source
//!   order; an or-pattern flattens its cases and a parenthesised pattern is
//!   unwrapped.
//! - Refuses any other pattern with an empty list (mechanism: `match`).
//!
//! ## Limits
//!
//! - Reads string literals only; a binding, range or path pattern contributes
//!   nothing.
//! - Does not deduplicate.

/// The string literals one pattern names.
pub fn Fn(Pattern:&Pat) -> Vec<String> {

	match Pattern {
		Pat::Lit(Each) => {
			match &Each.lit {
				Lit::Str(Value) => vec![Value.value()],

				_ => Vec::new(),
			}
		},

		Pat::Or(Each) => Each.cases.iter().flat_map(Fn).collect(),

		Pat::Paren(Each) => Fn(&Each.pat),

		_ => Vec::new(),
	}
}

use syn::{Lit, Pat};
