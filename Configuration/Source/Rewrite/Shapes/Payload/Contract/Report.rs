//! # Rewrite::Shapes::Payload::Contract::Report: what the stylesheet payload pass wrote

/// What the stylesheet payload pass wrote.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct ContractReportRowType {
	/// The sheets whose bytes were changed.
	pub Written: Vec<PathBuf>,

	/// The sheets that already carried their marker.
	pub Unchanged: usize,

	/// The files whose shell rewrite refused, with the reason.
	pub Refused: Vec<Refusal>,
}

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::{
	Payload::Contract::Refusal::ContractRefusalRow as Refusal,
	Program::Contract::Effect::ContractEffectEnum as Effect,
};
