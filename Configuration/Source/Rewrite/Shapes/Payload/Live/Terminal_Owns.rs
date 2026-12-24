//! # Rewrite::Shapes::Payload::Live::Terminal_Owns

use std::borrow::Cow;
use std::path::Path;
use std::path::PathBuf;

use crate::Rewrite::Shapes::Program::Contract::Effect::Enum as Effect;


/// Whether `Module` is a terminal media stylesheet.
pub(crate) fn Fn(Module:&str) -> bool {
	Module.contains("/workbench/contrib/terminal/browser/media/")
		&& Module.ends_with(".css")
}
