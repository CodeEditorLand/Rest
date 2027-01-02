//! # Rewrite::Shapes::Payload::Phase::Disable_Lazy_Paint: the `DisableLazyPaint` stylesheet payload phase

pub(crate) const Const: &str =
	include_str!("../../../Style/DisableLazyPaint.css");

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::Program::Contract::Effect::ContractEffectEnum as Effect;
