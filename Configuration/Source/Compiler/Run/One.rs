//! # Compiler::Run::One: compile one file to its destination
//!
//! ## What this is
//!
//! Reads one source file, maps it to its output path under the output root and
//! compiles it, returning what failed rather than reporting it.
//!
//! ## Why it exists
//!
//! Both drivers call this, so the sequential path and the concurrent path
//! cannot disagree about the destination mapping or the skip rules.
//!
//! ## What it refuses
//!
//! - A watched rebuild that collapses to the directory: a file named as its own
//!   root keeps its own name under the output directory.
//! - A read failure reported as a compile failure: `Read` tells the caller
//!   which stage failed.

use std::path::Path;

use crate::{Compiler, Compiler::Run::Diagnostic};

/// Compile one file, returning what failed rather than reporting it.
pub fn Fn(
	Compiler:&Compiler::Struct,

	File:&str,

	Root:&str,

	Output:&str,
) -> Result<(), Diagnostic::Struct> {
	let Path = Path::new(File);

	// A watched rebuild names one file as its root, and stripping that
	// file leaves nothing: the file keeps its own name under the output
	// directory rather than collapsing to the directory itself.
	let Relative = match Path.strip_prefix(Path::new(Root)) {
		Ok(Each) => {
			match Each.as_os_str().is_empty() {
				true => {
					match Path.file_name() {
						Some(Name) => Path::new(Name),

						None => Path,
					}
				},

				false => Each,
			}
		},

		Err(_) => Path,
	};

	let Destination = Path::new(Output).join(Relative).with_extension("js");

	let Source = match std::fs::read_to_string(Path) {
		Ok(Text) => Text,

		Err(Cause) => {
			return Err(Diagnostic::Struct {
				File:File.to_string(),

				Cause:Cause.to_string(),

				Read:true,
			});
		},
	};

	Compiler.Compile(File, Source, &Destination).map(|_| ()).map_err(|Cause| {
		Diagnostic::Struct {
			File:File.to_string(),

			Cause:Cause.to_string(),

			Read:false,
		}
	})
}
