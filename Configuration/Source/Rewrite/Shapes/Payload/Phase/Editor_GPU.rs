//! # Rewrite::Shapes::Payload::Phase::Editor_GPU: editor gpu

pub(crate) const Const: &str =
	include_str!("../../../Style/EditorGPULayer.css");

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::Program::Contract::Effect::ContractEffectEnum as Effect;
