//! # Fact::Upstream::EffectClaims::Normalise: one comparison spelling for claims and wires
//!
//! ## Contract
//!
//! - `Fn(<Wire>) -> String`: lowercase, with `.` and `:` both folded to `:`.
//! - `MUST` fold only `.` and `:`; every other character is lowercased
//!   (mechanism: `match` per char).
//!
//! ## Limits
//!
//! - ASCII lowercase only; a non-ASCII character keeps its case.
//! - Does not strip whitespace.

/// Fold a claim or wire into one comparison spelling: lowercase, with `.`
/// and `:` both treated as the wire separator.
pub fn Fn(Wire:&str) -> String {

	Wire.chars()
		.map(|Each| {
			match Each {
				'.' | ':' => ':',

				Other => Other.to_ascii_lowercase(),
			}
		})
		.collect()
}
