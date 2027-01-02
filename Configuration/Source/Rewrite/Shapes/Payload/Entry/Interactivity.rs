//! # Rewrite::Shapes::Payload::Entry::Interactivity: the `WorkbenchInteractivity` payload entry

pub(crate) const Const: &str = Payload!("WorkbenchInteractivity");

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::{
	Payload::Macro::Payload,
	Program::Contract::Effect::ContractEffectEnum as Effect,
};
