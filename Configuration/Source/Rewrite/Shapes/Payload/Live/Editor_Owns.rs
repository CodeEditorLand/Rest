//! # Rewrite::Shapes::Payload::Live::Editor_Owns: whether `Module` is an `editor/browser/**/*.css` sheet

/// Whether `Module` is an `editor/browser/**/*.css` sheet.
pub(crate) fn Fn(Module: &str) -> bool {
	Module.contains("/editor/browser/") && Module.ends_with(".css")
}

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::Program::Contract::Effect::ContractEffectEnum as Effect;
