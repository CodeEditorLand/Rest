//! # Rewrite::Shapes::Payload::Entry::Polling: polling

pub(crate) const Const: &str = Payload!("StripBackgroundPolling");

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::{
	Payload::Macro::Payload,
	Program::Contract::Effect::ContractEffectEnum as Effect,
};
