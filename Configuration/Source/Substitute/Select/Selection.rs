//! # Substitute::Select::Selection

use crate::Substitute::Type;


/// The answer to "which contract owns this module".
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Enum<'a> {
	/// One contract owns the module.
	One(&'a Type::Substitution::Struct),

	/// No contract owns the module.
	None,

	/// More than one contract names the module.
	Ambiguous {
		/// The identities that matched, in registry order.
		Identities:Vec<String>,
	},
}
