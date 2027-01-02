//! # Rewrite::Shapes::Payload::Entry::Lazy_Paint: the `DisableLazyPaint` payload entry

pub(crate) const Const: &str = Payload!("DisableLazyPaint");

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::{
	Payload::Macro::Payload,
	Program::Contract::Effect::ContractEffectEnum as Effect,
};
