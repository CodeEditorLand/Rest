/// The Electron IPC module path inside a root.
pub const Const:&str = "vs/platform/ipc/electron-browser/mainProcessService.js";

use std::path::{Path, PathBuf};

use LibraryRest::Apply;
use LibraryRest::Substitute;

use crate::Support::Root::Fn as Root;
use crate::Support::Selected::Fn as Selected;
use crate::Support::Write::Fn as Write;
