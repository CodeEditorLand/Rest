use LibraryRest::Substitute;

use crate::Support::Electron::Fn as Electron;
use crate::Support::Contract::Fn as Contract;
use crate::Support::Reason::Fn as Reason;
use crate::Support::Write::Fn as Write;

/// The shared-process contract as declared.
pub fn Fn() -> Substitute::Type::Substitution::Struct {
	Substitute::Contract::Service::SharedProcessService::Fn()
}
