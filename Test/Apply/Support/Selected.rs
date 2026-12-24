use std::path::{Path, PathBuf};

use LibraryRest::Apply;
use LibraryRest::Substitute;

use crate::Support::Root::Fn as Root;
use crate::Support::Module::Const as Module;
use crate::Support::Write::Fn as Write;

/// The one contract these fixtures select.
pub fn Fn() -> Vec<Substitute::Type::Substitution::Struct> {
	vec![Substitute::Contract::Service::ElectronIPCMainProcessService::Fn()]
}
