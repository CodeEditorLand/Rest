//! # Policy::Permit: whether the grants authorise one operation

/// Whether the grants authorise one operation.
pub fn Fn(Operation:&str, Grants:&[Grant]) -> Decision {

	match Review(Operation) {
		Decision::Allow => Decision::Allow,

		Decision::Refuse => {
			match Grants.iter().any(|Each| {
				Each.Operation == Operation
					&& !Each.Target.trim().is_empty()

					&& !Each.Scope.trim().is_empty()
			}) {
				true => Decision::Allow,

				false => Decision::Refuse,
			}
		},

		// An unclassified operation never acquires authority by being unknown.
		Decision::Unknown => Decision::Refuse,
	}
}

use super::{
	Decision::PolicyDecisionEnum as Decision,
	Grant::PolicyGrant as Grant,
	Review::Fn as Review,
};
