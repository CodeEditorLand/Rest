//! # Rewrite::Shapes::Payload::Contract::Refusal: one file whose shell rewrite refused, with the reason

/// One file whose shell rewrite refused, with the reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContractRefusalRow {
	/// The file the pass could not rewrite.
	pub Path: PathBuf,

	/// Why the rewrite refused.
	pub Reason: String,
}

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::Program::Contract::Effect::ContractEffectEnum as Effect;
