/// The refusal reason of a contract.
///
/// # Panics
///
/// Panics when the contract materialises instead of being refused.
pub fn Fn(Each:&Substitute::Type::Substitution::Struct) -> String {

	match Substitute::Materialize::Fn(Each) {
		Substitute::Type::Materialization::Enum::Refused { Reason } => Reason,

		Substitute::Type::Materialization::Enum::Ok { .. } => {
			panic!("the contract must be refused");
		},
	}
}

use LibraryRest::Substitute;

use crate::Support::{
	Contract::Fn as Contract,
	Electron::Fn as Electron,
	Shared::Fn as Shared,
	Write::Fn as Write,
};
