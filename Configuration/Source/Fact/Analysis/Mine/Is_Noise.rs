//! # Fact::Analysis::Mine::Is_Noise: whether a callee name is noise
//!
//! ## Contract
//!
//! - `Fn(<Name>) -> bool`: true when the name is shorter than 5 chars, starts
//!   with `_` or `$`, or is listed in `Noise`.
//!
//! ## Limits
//!
//! - A fixed noise fence; an unlisted common member is still mined.

/// Whether a callee name is noise (too short, a builtin, a common member or a
/// private helper).
pub(super) fn Fn(Name:&str) -> bool {

	Name.len() < 5
		|| Name.starts_with('_')

		|| Name.starts_with('$')

		|| Noise::Const.contains(&Name)
}

use super::Noise;
