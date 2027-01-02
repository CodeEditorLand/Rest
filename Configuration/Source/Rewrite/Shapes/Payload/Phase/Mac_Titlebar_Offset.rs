//! # Rewrite::Shapes::Payload::Phase::Mac_Titlebar_Offset: the `MacTitlebarOffset` stylesheet payload phase

pub(crate) const Const: &str =
	include_str!("../../../Style/MacTitlebarOffset.css");

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::Program::Contract::Effect::ContractEffectEnum as Effect;
