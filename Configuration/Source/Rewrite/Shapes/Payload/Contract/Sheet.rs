//! # Rewrite::Shapes::Payload::Contract::Sheet: one stylesheet payload: the path predicate, the marker and the sheet text

/// One stylesheet payload: the path predicate, the marker and the sheet text.
pub(crate) struct ContractSheet {
	/// The sheet file name in the live payload directory (`Style/<Name>.css`).
	pub(crate) Name: &'static str,

	/// Whether the module path is owned by this sheet.
	pub(crate) Owns: fn(&str) -> bool,

	/// The build-time marker that proves the sheet already landed.
	pub(crate) Marker: &'static str,

	/// The sheet text appended to the owned file.
	pub(crate) Text: &'static str,
}

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::Program::Contract::Effect::ContractEffectEnum as Effect;
