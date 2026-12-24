//! # Rewrite::Shapes::Payload::Live::Live_Path


/// Where one entry's live program lives inside the payload directory.
pub(crate) fn Fn(Dir:&Path, Name:&str) -> PathBuf {
	match Name.strip_prefix("Polyfill") {
		Some(Rest) => Dir.join("Polyfill").join(format!("{Rest}.js")),

		None => Dir.join("Program").join("Payload").join(format!("{Name}.js")),
	}
}

use std::borrow::Cow;
use std::path::Path;
use std::path::PathBuf;

use crate::Rewrite::Shapes::Program::Contract::Effect::Enum as Effect;
