//! # Test::Apply::Support::Selected: the one contract these fixtures select

/// The one contract these fixtures select.
pub fn Fn() -> Vec<Substitute::Type::Substitution::TypeSubstitution> {
	vec![Substitute::Contract::Service::ElectronIPCMainProcessService::Fn()]
}

use std::path::{Path, PathBuf};

use LibraryRest::{Apply, Substitute};

use crate::Support::{
	Module::Const as Module,
	Root::Fn as Root,
	Write::Fn as Write,
};
