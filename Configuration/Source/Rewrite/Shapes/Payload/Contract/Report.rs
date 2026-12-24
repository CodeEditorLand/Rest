//! # Rewrite::Shapes::Payload::Contract::Report

use std::borrow::Cow;
use std::path::Path;
use std::path::PathBuf;

use crate::Rewrite::Shapes::Program::Contract::Effect::Enum as Effect;
use crate::Rewrite::Shapes::Payload::Contract::Refusal::Struct as Refusal;


/// What the stylesheet payload pass wrote.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Struct {
	/// The sheets whose bytes were changed.
	pub Written:Vec<PathBuf>,

	/// The sheets that already carried their marker.
	pub Unchanged:usize,

	/// The files whose shell rewrite refused, with the reason.
	pub Refused:Vec<Refusal>,
}
