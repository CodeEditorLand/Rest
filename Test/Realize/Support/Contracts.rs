use LibraryRest::Realize;
use LibraryRest::Substitute;

use crate::Support::Fn::Fn as Helper_Fn;

/// The contracts this test product selected.
pub fn Fn() -> Vec<Substitute::Type::Substitution::Struct> {
	Substitute::Contract::Registry::Registry::Fn()
}
