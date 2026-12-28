//! # Rewrite::Shapes::Payload::Entry::Workbench_Entries

/// Every workbench entry module: the browser entry (Server route, Sky static
/// routes), the Electron desktop entry and the Sessions desktop entry. The
/// `sessions` bundle variant boots `sessions.js` directly, so it must receive
/// the same shell payloads as the other two entries.
pub(crate) const Const:&[&str] = &[
	"vs/code/browser/workbench/workbench.js",

	"vs/code/electron-browser/workbench/workbench.js",

	"vs/sessions/electron-browser/sessions.js",
];

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::Program::Contract::Effect::Enum as Effect;
