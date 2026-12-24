use LibraryRest::Substitute;

use crate::Support::Shared::Fn as Shared;
use crate::Support::Contract::Fn as Contract;
use crate::Support::Reason::Fn as Reason;
use crate::Support::Write::Fn as Write;

/// The Electron IPC contract as declared.
pub fn Fn() -> Substitute::Type::Substitution::Struct {
	Substitute::Contract::Service::ElectronIPCMainProcessService::Fn()
}
