//! # Rewrite::Shapes::Payload::Phase::Eager_Lifecycle: eager lifecycle

pub(crate) const Const: &str = Payload!("EagerLifecyclePhase");

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::{
	Payload::Macro::Payload,
	Program::Contract::Effect::ContractEffectEnum as Effect,
};
