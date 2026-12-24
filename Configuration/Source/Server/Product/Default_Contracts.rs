//! # Server::Product::Default_Contracts

use std::path::Path;

use crate::Apply;
use crate::Configure;
use crate::Define;
use crate::Disable;
use crate::Realize;
use crate::Rewrite;
use crate::Sequential;
use crate::Substitute;


/// The contracts Rest ships a provider for.
pub(crate) fn Fn() -> Vec<Substitute::Type::Substitution::Struct> {
	Substitute::Contract::Registry::Realised::Fn()
}
