//! # Rewrite::Shapes::Payload::Phase::Editor_GPU: the `EditorGPULayer` stylesheet payload phase

pub(crate) const Const: &str =
	include_str!("../../../Style/EditorGPULayer.css");

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::Program::Contract::Effect::ContractEffectEnum as Effect;
