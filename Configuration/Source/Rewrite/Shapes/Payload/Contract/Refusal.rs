//! # Rewrite::Shapes::Payload::Contract::Refusal


/// One file whose shell rewrite refused, with the reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The file the pass could not rewrite.
	pub Path:PathBuf,

	/// Why the rewrite refused.
	pub Reason:String,
}

use std::borrow::Cow;
use std::path::Path;
use std::path::PathBuf;

use crate::Rewrite::Shapes::Program::Contract::Effect::Enum as Effect;
