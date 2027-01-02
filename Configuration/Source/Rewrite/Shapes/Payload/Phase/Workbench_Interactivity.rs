//! # Rewrite::Shapes::Payload::Phase::Workbench_Interactivity: the `WorkbenchInteractivity` stylesheet payload phase

pub(crate) const Const: &str =
	include_str!("../../../Style/WorkbenchInteractivity.css");

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::Program::Contract::Effect::ContractEffectEnum as Effect;
