//! # Rewrite::Shapes::Payload::Live::Accessor_Text: the standalone `CELExposeAccessor` module text, live when the watch compiled it (`Program/Payload/CELExposeAccessor.js`), else the embedded copy

/// The standalone `CELExposeAccessor` module text, live when the watch compiled
/// it (`Program/Payload/CELExposeAccessor.js`), else the embedded copy.
pub fn Fn() -> String {
	crate::Rewrite::Contract::Live_Compiled::Fn(
		"Payload",
		"CELExposeAccessor",
		Accessor_Module,
	)
}

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::{
	Payload::Phase::Accessor_Module::Const as Accessor_Module,
	Program::Contract::Effect::ContractEffectEnum as Effect,
};
