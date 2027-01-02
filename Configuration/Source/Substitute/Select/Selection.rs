//! # Substitute::Select::Selection: the answer to "which contract owns this module"

/// The answer to "which contract owns this module".
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelectSelectionEnum<'a> {
	/// One contract owns the module.
	One(&'a Type::Substitution::TypeSubstitution),

	/// No contract owns the module.
	None,

	/// More than one contract names the module.
	Ambiguous {
		/// The identities that matched, in registry order.
		Identities: Vec<String>,
	},
}

use crate::Substitute::Type;
