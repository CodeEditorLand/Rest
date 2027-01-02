//! # Test::Substitute::Support::Reason: the refusal reason of a contract

/// The refusal reason of a contract.
///
/// # Panics
///
/// Panics when the contract materialises instead of being refused.
pub fn Fn(Each: &Substitute::Type::Substitution::TypeSubstitution) -> String {
	match Substitute::Materialize::Fn(Each) {
		Substitute::Type::Materialization::TypeMaterialization::Refused {
			Reason,
		} => Reason,

		Substitute::Type::Materialization::TypeMaterialization::Ok {
			..
		} => {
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
