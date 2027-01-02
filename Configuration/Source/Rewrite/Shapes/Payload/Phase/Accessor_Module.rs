//! # Rewrite::Shapes::Payload::Phase::Accessor_Module: the `CELExposeAccessor` payload phase entry

pub(crate) const Const: &str = Payload!("CELExposeAccessor");

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::{
	Payload::Macro::Payload,
	Program::Contract::Effect::ContractEffectEnum as Effect,
};
