//! # Policy::Review: classify one operation

/// Classify one operation.
pub fn Fn(Operation: &str) -> Decision {
	match Sensitive().contains(&Operation) {
		true => Decision::Refuse,

		false => {
			match Ordinary().contains(&Operation) {
				true => Decision::Allow,

				false => Decision::Unknown,
			}
		},
	}
}

use super::{
	Decision::PolicyDecisionEnum as Decision,
	Ordinary::Fn as Ordinary,
	Sensitive::Fn as Sensitive,
};
