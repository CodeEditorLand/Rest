//! # Compiler::Write: the emitted module and its map on disk
//!
//! ## What this is
//!
//! The I/O half of the compile: create the destination's parent directory,
//! write the module, write the map beside it under the same base name.
//!
//! ## Why it exists
//!
//! `Compiler::Struct::Compile` mixed the OXC pipeline with the filesystem. The
//! write is the only part that can fail for a reason the compiler did not
//! cause (a missing directory, a full disk, a read-only tree), so it is one
//! function that does nothing else.
//!
//! ## What it refuses
//!
//! - A map written away from its module: the map is written under the same base
//!   name, which is what the `sourceMappingURL` comment in the code points at.
//! - A missing parent directory: created before the write, never assumed.
//! - A silent write failure: `Write!` names the file in the error.

use std::path::Path;

/// Write the module, and the map beside it when one was produced.
pub fn Fn(Output:&Path, Code:&str, Map:&Option<String>) -> anyhow::Result<()> {
	match Output.parent() {
		Some(Parent) => {
			std::fs::create_dir_all(Parent)?;
		},

		None => {},
	}

	Write!(Output, Code);

	match Map {
		Some(Each) => {
			Write!(&format!("{}.map", Output.display()), Each);
		},

		None => {},
	}

	Ok(())
}
