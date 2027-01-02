//! # Test::SubstituteInfer::Support::Electron: the Electron IPC contract

/// The Electron IPC contract.
pub fn Fn() -> Substitute::Type::Substitution::TypeSubstitution {
	Substitute::Contract::Service::ElectronIPCMainProcessService::Fn()
}

use LibraryRest::Substitute;

use crate::Support::{Set::Fn as Set, Surface::Fn as Surface};
