//! # Rewrite::Shapes::Payload::Phase::Disable_Lazy_Paint: disable lazy paint

pub(crate) const Const: &str =
	include_str!("../../../Style/DisableLazyPaint.css");

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::Program::Contract::Effect::ContractEffectEnum as Effect;
