//! # Rewrite::Shapes::Payload::Contract::Entry: one payload Rest prepends to a workbench entry module

/// One payload Rest prepends to a workbench entry module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContractEntryRow {
	/// The payload name, as reported in refusals and diagnostics.
	pub Name: &'static str,

	/// The module suffixes this payload targets.
	pub Modules: &'static [&'static str],

	/// The build-time marker that proves the payload already landed.
	pub Marker: &'static str,

	/// The compiled program text prepended to the module (embedded, or read
	/// from the live payload directory in a `Rest Watch` session).
	pub Program: Cow<'static, str>,

	/// Whether this is a UI/rendering payload, skipped under `DisableUIFixes`.
	pub UI: bool,
}

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::Program::Contract::Effect::ContractEffectEnum as Effect;
