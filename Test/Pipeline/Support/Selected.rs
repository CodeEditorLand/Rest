/// The one contract this fixture tree selects.
pub fn Fn() -> Vec<Substitute::Type::Substitution::Struct> {
	vec![Substitute::Contract::Service::ElectronIPCMainProcessService::Fn()]
}

use std::path::{Path, PathBuf};

use LibraryRest::Apply;
use LibraryRest::Substitute;

use crate::Support::Root::Fn as Root;
use crate::Support::Write::Fn as Write;
use crate::Support::Tree::Fn as Tree;
