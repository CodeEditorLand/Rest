//! # Test::Substitute::Support::Shared: the shared-process contract as declared

/// The shared-process contract as declared.
pub fn Fn() -> Substitute::Type::Substitution::TypeSubstitution {
	Substitute::Contract::Service::SharedProcessService::Fn()
}

use LibraryRest::Substitute;

use crate::Support::{
	Contract::Fn as Contract,
	Electron::Fn as Electron,
	Reason::Fn as Reason,
	Write::Fn as Write,
};
