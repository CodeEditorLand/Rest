//! # Test::Apply::Support::Module: the Electron IPC module path inside a root

/// The Electron IPC module path inside a root.
pub const Const: &str =
	"vs/platform/ipc/electron-browser/mainProcessService.js";

use std::path::{Path, PathBuf};

use LibraryRest::{Apply, Substitute};

use crate::Support::{
	Root::Fn as Root,
	Selected::Fn as Selected,
	Write::Fn as Write,
};
