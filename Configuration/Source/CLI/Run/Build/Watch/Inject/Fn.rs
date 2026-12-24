//! # CLI::Run::Build::Watch::Inject::Fn: patch every HTML file under a target
//!
//! ## Contract
//!
//! - `Fn(Target:&Path, Port:u16) -> usize`: patches every HTML file under
//!   `Target` and returns the number changed.
//!
//! ## Limits
//!
//! - Build-owned asset directories are skipped; unreadable files are ignored.

/// Patch every HTML file under `Target`; returns the number changed.
pub fn Fn(Target:&Path, Port:u16) -> usize {
	let mut Files:Vec<PathBuf> = Vec::new();

	Collect::Fn(Target, &mut Files);

	let mut Changed = 0;

	for File in Files {
		if Fn_File::Fn(&File, Port) {
			Changed += 1;
		}
	}

	Changed
}

use std::path::{Path, PathBuf};

use super::Collect;
use super::Fn_File;
