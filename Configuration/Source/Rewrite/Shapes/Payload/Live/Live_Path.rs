//! # Rewrite::Shapes::Payload::Live::Live_Path: where one entry's live program lives inside the payload directory

/// Where one entry's live program lives inside the payload directory.
pub(crate) fn Fn(Dir: &Path, Name: &str) -> PathBuf {
	match Name.strip_prefix("Polyfill") {
		Some(Rest) => Dir.join("Polyfill").join(format!("{Rest}.js")),

		None => Dir.join("Program").join("Payload").join(format!("{Name}.js")),
	}
}

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::Program::Contract::Effect::ContractEffectEnum as Effect;
