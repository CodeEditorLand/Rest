//! # Rewrite::Shapes::Payload::Macro: include one compiled payload program from `OUT_DIR/Rewrite/Program/Payload`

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

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

pub(crate) use Payload;

use crate::Rewrite::Shapes::Program::Contract::Effect::ContractEffectEnum as Effect;
