//! # Rewrite::Shapes::Payload::Phase::Terminal_GPU: the `TerminalGPULayer` stylesheet payload phase

pub(crate) const Const: &str =
	include_str!("../../../Style/TerminalGPULayer.css");

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::Program::Contract::Effect::ContractEffectEnum as Effect;
