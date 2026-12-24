//! # Rewrite::Shapes::Payload::Contract::Entry

use std::borrow::Cow;
use std::path::Path;
use std::path::PathBuf;

use crate::Rewrite::Shapes::Program::Contract::Effect::Enum as Effect;


/// One payload Rest prepends to a workbench entry module.
pub struct Struct {
	/// The payload name, as reported in refusals and diagnostics.
	pub Name:&'static str,

	/// The module suffixes this payload targets.
	pub Modules:&'static [&'static str],

	/// The build-time marker that proves the payload already landed.
	pub Marker:&'static str,

	/// The compiled program text prepended to the module (embedded, or read
	/// from the live payload directory in a `Rest Watch` session).
	pub Program:Cow<'static, str>,

	/// Whether this is a UI/rendering payload, skipped under `DisableUIFixes`.
	pub UI:bool,
}
