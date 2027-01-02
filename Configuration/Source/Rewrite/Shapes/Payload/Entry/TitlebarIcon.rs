//! # Rewrite::Shapes::Payload::Entry::TitlebarIcon: the `TitlebarIcon` payload entry

pub(crate) const Const: &str = Payload!("TitlebarIcon");

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::{
	Payload::Macro::Payload,
	Program::Contract::Effect::ContractEffectEnum as Effect,
};
