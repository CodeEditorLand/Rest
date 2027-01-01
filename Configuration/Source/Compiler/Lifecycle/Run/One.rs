//! # Compiler::Lifecycle::Run::One: compile one file to its destination
//!
//! ## Contract
//!
//! - `Fn(<Compiler>, <File>, <Root>, <Output>) -> Result<(), <Diagnostic>>`:
//!   maps `File` under `Output`, replacing its extension with `js`, reads the
//!   source, rebases relative specifiers that escape `Root` for the relocated
//!   destination and compiles it.
//! - Under `RestReactorBuild`, the rebase context is handed to the single parse
//!   inside the compile instead of reparsing the source beforehand.
//! - Refuses a watched rebuild that collapses to the directory: a file named as
//!   its own root keeps its own name under `Output` (mechanism: empty-prefix
//!   match).
//! - Refuses a read failure reported as a compile failure: `Read` distinguishes
//!   the two (mechanism: `Diagnostic::RunDiagnostic` field).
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
	Compiler: &Compiler::RestCompiler,

	File: &str,

	Root: &str,

	Output: &str,
) -> Result<(), Diagnostic::RunDiagnostic> {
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

	let Source = R!(Take_Ok(Hosted::Scan::File::Text(Path), Text, Cause, {
		return Err(Diagnostic::RunDiagnostic {
			File: File.to_string(),

			Cause: Cause.to_string(),

			Read: true,
		});
	}));

	// With `RestReactorBuild` the rebase is applied to the parsed AST inside
	// the one parse the compiler already performs: the source is neither
	// parsed a second time nor copied before compilation.
	#[cfg(not(feature = "RestReactorBuild"))]
	let Source = super::Rebase::Fn::Fn(&Source, File, Root, &Destination);

	#[cfg(feature = "RestReactorBuild")]
	let Rebase = super::Rebase::Context::Fn(File, Root, &Destination);

	#[cfg(not(feature = "RestReactorBuild"))]
	let Compiled = Compiler.Compile(File, Source, &Destination);

	#[cfg(feature = "RestReactorBuild")]
	let Compiled = Compiler.CompileRebased(
		File,
		Source.to_string(),
		&Destination,
		&Rebase,
	);

	Compiled.map(|_| ()).map_err(|Cause| {
		Diagnostic::RunDiagnostic {
			Cause: Cause.to_string(),

			File: File.to_string(),

			Read: false,
		}
	})
}

use std::path::Path;

use crate::{Compiler, Compiler::Lifecycle::Run::Diagnostic};
