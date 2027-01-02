//! # Rewrite::Shapes::Payload::Phase::Eager_Idle: the `EagerIdleValue` payload phase entry

pub(crate) const Const: &str = Payload!("EagerIdleValue");

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::{
	Payload::Macro::Payload,
	Program::Contract::Effect::ContractEffectEnum as Effect,
};
