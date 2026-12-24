//! # Compiler::Lifecycle::Run::One: compile one file to its destination
//!
//! ## Contract
//!
//! - `Fn(<Compiler>, <File>, <Root>, <Output>) -> Result<(), <Diagnostic>>`:
//!   maps `File` under `Output`, replacing its extension with `js`, reads the
//!   source, rebases relative specifiers that escape `Root` for the relocated
//!   destination and compiles it.
//! - Refuses a watched rebuild that collapses to the directory: a file named as
//!   its own root keeps its own name under `Output` (mechanism: empty-prefix
//!   match).
//! - Refuses a read failure reported as a compile failure: `Read` distinguishes
//!   the two (mechanism: `Diagnostic::Struct` field).
//!
//! ## Limits
//!
//! - The destination always has its extension replaced by `js`.
//! - It reports nothing; the caller receives the diagnostic.

/// Compile one file, returning what failed rather than reporting it.
///
/// # Errors
///
/// Returns a diagnostic with `Read: true` when the file cannot be read, or
/// `Read: false` when compilation fails.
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

	let Source = R!(Take_Ok(std::fs::read_to_string(Path), Text, Cause, {
		return Err(Diagnostic::Struct {
			File:File.to_string(),

			Cause:Cause.to_string(),

			Read:true,
		});
	}));

	let Source = super::Rebase::Fn::Fn(&Source, File, Root, &Destination);

	Compiler.Compile(File, Source, &Destination).map(|_| ()).map_err(|Cause| {
		Diagnostic::Struct {
			Cause:Cause.to_string(),

			File:File.to_string(),

			Read:false,
		}
	})
}

use std::path::Path;

use crate::{Compiler, Compiler::Lifecycle::Run::Diagnostic};
