//! # Worker: one worker file wrapped for its context
//!
//! ## Contract
//!
//! - `Fn(<Source>, <Output>, <Kind>) -> anyhow::Result<()>`: reads the worker
//!   source, prepends `Bootstrap::Fn(<Kind>, <Source>, &[])` with the source
//!   path rendered with `/` separators and a `// Worker source` line, creates
//!   the output directory and writes the result to `<Output>`.
//! - `MUST NOT` compile the worker's TypeScript: the caller compiles it with
//!   `Compiler::Struct::Compile` first; this function only wraps the text it
//!   reads.
//! - Refuses an unreadable source or a failed write with `anyhow::Result`
//!   (mechanism: `Read!` / `Write!` propagate the error).
//!
//! ## Limits
//!
//! - Does not parse, transform or choose the kind; `<Kind>` decides the
//!   bootstrap.
//! - Does not write a source map or create a `Bootstrap::Shared` wrapper; only
//!   `Bootstrap::Fn` is prepended.


use std::path::Path;
use crate::Worker::Bootstrap;
use crate::Worker::Kind;

pub mod Bootstrap;

pub mod Detect;

pub mod Info;

pub mod Kind;


/// Wrap one worker source for its context and write the output.
///
/// # Errors
///
/// Returns an error when `<Source>` cannot be read or `<Output>` cannot be
/// written, with the failing path in the message.
pub fn Fn(Source:&Path, Output:&Path, Kind:&Kind::Enum) -> anyhow::Result<()> {
	let Text = Read!(Source);

	// The source path becomes the bootstrap's import specifier, which is
	// generated JavaScript text and therefore uses `/` on every host.
	let Entry = Source.to_string_lossy().replace('\\', "/");

	let mut Result = Bootstrap::Fn(Kind, &Entry, &[]);

	Result.push_str("\n// Worker source\n");

	Result.push_str(&Text);

	match Output.parent() {
		Some(Parent) => {
			std::fs::create_dir_all(Parent)?;
		},

		None => {},
	}

	Write!(Output, Result);

	Ok(())
}
