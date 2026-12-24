//! # Fact::Member::StateFamilies::Wanted: whether a family name carries a state suffix
//!
//! ## Contract
//!
//! - `Fn(<Name>) -> bool`: true when the name ends with `State`, `Phase`,
//!   `Kind`, `Reason`, `Mode` or `Constants`.
//!
//! ## Limits
//!
//! - A suffix test only; the enum must also be `const` for a row to be
//!   emitted.

/// A family name ends with one of the state-vocabulary suffixes.
pub(super) fn Fn(Name:&str) -> bool {
	["State", "Phase", "Kind", "Reason", "Mode", "Constants"]
		.iter()
		.any(|Suffix| Name.ends_with(Suffix))
}
