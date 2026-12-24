//! # Rewrite::Shapes::Payload::Entry::Workbench_Entries


/// Both workbench entry modules: the browser entry (Server route, Sky static
/// routes) and the Electron desktop entry.
pub(crate) const Const:&[&str] = &[
	"vs/code/browser/workbench/workbench.js",
	"vs/code/electron-browser/workbench/workbench.js",
];

use std::borrow::Cow;
use std::path::Path;
use std::path::PathBuf;

use crate::Rewrite::Shapes::Program::Contract::Effect::Enum as Effect;
