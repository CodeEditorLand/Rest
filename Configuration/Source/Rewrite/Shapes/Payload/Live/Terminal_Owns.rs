//! # Rewrite::Shapes::Payload::Live::Terminal_Owns: whether `Module` is a terminal media stylesheet

/// Whether `Module` is a terminal media stylesheet.
pub(crate) fn Fn(Module: &str) -> bool {
	Module.contains("/workbench/contrib/terminal/browser/media/")
		&& Module.ends_with(".css")
}

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::Program::Contract::Effect::ContractEffectEnum as Effect;
