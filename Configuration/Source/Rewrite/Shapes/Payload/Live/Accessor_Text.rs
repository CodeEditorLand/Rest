//! # Rewrite::Shapes::Payload::Live::Accessor_Text


/// The standalone `CELExposeAccessor` module text, live when the watch compiled
/// it (`Program/Payload/CELExposeAccessor.js`), else the embedded copy.
pub fn Fn() -> String {
	crate::Rewrite::Contract::Live_Compiled::Fn(
		"Payload",
		"CELExposeAccessor",
		Accessor_Module,
	)
}

use std::borrow::Cow;
use std::path::Path;
use std::path::PathBuf;

use crate::Rewrite::Shapes::Program::Contract::Effect::Enum as Effect;
use crate::Rewrite::Shapes::Payload::Phase::Accessor_Module::Const as Accessor_Module;
