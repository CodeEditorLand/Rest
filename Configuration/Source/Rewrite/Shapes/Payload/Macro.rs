//! # Rewrite::Shapes::Payload::Macro

use std::borrow::Cow;
use std::path::Path;
use std::path::PathBuf;

use crate::Rewrite::Shapes::Program::Contract::Effect::Enum as Effect;


/// Include one compiled payload program from
/// `OUT_DIR/Rewrite/Program/Payload`.
macro_rules! Payload {
	($Path:literal) => {
		include_str!(concat!(
			env!("OUT_DIR"),
			"/Rewrite/Program/Payload/",
			$Path,
			".js"
		))
	};
}

pub(crate) use Payload;
