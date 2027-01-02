//! # Rewrite::Shapes::Payload::Live::Targets: whether one payload entry targets `Module`

/// Whether one payload entry targets `Module`.
pub(crate) fn Fn(Entry: &Entry, Module: &str) -> bool {
	Entry.Modules.iter().any(|Suffix| Module.ends_with(*Suffix))
}

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::{
	Payload::Contract::Entry::ContractEntryRow as Entry,
	Program::Contract::Effect::ContractEffectEnum as Effect,
};
