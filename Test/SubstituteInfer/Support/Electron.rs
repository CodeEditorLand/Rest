use LibraryRest::Substitute;

use crate::Support::Surface::Fn as Surface;
use crate::Support::Set::Fn as Set;

/// The Electron IPC contract.
pub fn Fn() -> Substitute::Type::Substitution::Struct {
	Substitute::Contract::Service::ElectronIPCMainProcessService::Fn()
}
