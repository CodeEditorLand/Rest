//! # Test::Pipeline::Support::Selected: the one contract this fixture tree selects

/// The one contract this fixture tree selects.
pub fn Fn() -> Vec<Substitute::Type::Substitution::TypeSubstitution> {
	vec![Substitute::Contract::Service::ElectronIPCMainProcessService::Fn()]
}

use std::path::{Path, PathBuf};

use LibraryRest::{Apply, Substitute};

use crate::Support::{Root::Fn as Root, Tree::Fn as Tree, Write::Fn as Write};
