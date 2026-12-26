//! # Bundle::Workbench::Publish::Remove_Path: remove one path
//!
//! ## Contract
//!
//! - `Fn(&Path) -> std::io::Result<()>`: removes one path whether it is a file
//!   or a directory; an absent path is `Ok(())`.
//!
//! ## Limits
//!
//! - It does not follow a symlink target specially.

/// Remove one path whether it is a file or a directory.
pub(in crate::Bundle::Workbench) fn Fn(Path:&Path) -> std::io::Result<()> {

	if Path.is_dir() {
		std::fs::remove_dir_all(Path)
	} else if Path.exists() {
		std::fs::remove_file(Path)
	} else {
		Ok(())
	}
}

use std::path::Path;
