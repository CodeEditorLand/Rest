//! # Rewrite::Shapes::Payload::Live::Editor_Owns


/// Whether `Module` is an `editor/browser/**/*.css` sheet.
pub(crate) fn Fn(Module:&str) -> bool {
	Module.contains("/editor/browser/") && Module.ends_with(".css")
}

use std::borrow::Cow;
use std::path::Path;
use std::path::PathBuf;

use crate::Rewrite::Shapes::Program::Contract::Effect::Enum as Effect;
