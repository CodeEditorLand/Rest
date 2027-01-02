//! # Rewrite::Shapes::Payload::Live::Live_Dir: the live payload directory (`RestPayloadDir`), when a watch session sets it

/// The live payload directory (`RestPayloadDir`), when a watch session sets
/// it. Programs are read from disk per call so an edited polyfill or payload
/// program takes effect on the next transform without rebuilding Rest.
pub fn Fn() -> Option<PathBuf> {
	Hosted::Environment::Read::String("RestPayloadDir")
		.map(PathBuf::from)
		.filter(|Each| !Each.as_os_str().is_empty())
}

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::Program::Contract::Effect::ContractEffectEnum as Effect;
