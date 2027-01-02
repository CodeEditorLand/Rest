//! # Substitute::Select::ForServices: the contracts whose service token is selected

/// The contracts whose service token is selected.
///
/// An empty selection means "every contract the caller supplied", which keeps a
/// standalone invocation working. A non-empty one is the product saying which
/// services it replaces, and the module locator is then only how Rest finds
/// them - not how the decision was made.
pub fn Fn(
	Contracts: &[crate::Substitute::Type::Substitution::TypeSubstitution],

	Services: &[&str],
) -> Vec<crate::Substitute::Type::Substitution::TypeSubstitution> {
	match Services.is_empty() {
		true => Contracts.to_vec(),

		false => {
			Contracts
				.iter()
				.filter(|Each| Services.contains(&Each.Service))
				.cloned()
				.collect()
		},
	}
}

use crate::Substitute::Type;
