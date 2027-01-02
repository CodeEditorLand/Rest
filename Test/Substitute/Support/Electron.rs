//! # Test::Substitute::Support::Electron: the Electron IPC contract as declared

/// The Electron IPC contract as declared.
pub fn Fn() -> Substitute::Type::Substitution::TypeSubstitution {
	Substitute::Contract::Service::ElectronIPCMainProcessService::Fn()
}

use LibraryRest::Substitute;

use crate::Support::{
	Contract::Fn as Contract,
	Reason::Fn as Reason,
	Shared::Fn as Shared,
	Write::Fn as Write,
};
