//! # Worker: one worker file wrapped for its context
//!
//! ## Contract
//!
//! - `Fn(<Source>, <Output>, <Kind>) -> anyhow::Result<()>`: reads the worker
//!   source, prepends `Bootstrap::Fn(<Kind>, <Source>, &[])` with the source
//!   path rendered with `/` separators and a `// Worker source` line, and
//!   writes the result to `<Output>` through `Write!` (which creates missing
//!   parents through `Hosted::File::Writes::WriteChanged`).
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
pub fn Fn(
	Source: &Path,

	Output: &Path,

	Kind: &Kind::WorkerKindEnum,
) -> anyhow::Result<()> {
	let Text = Read!(Source);

	// The source path becomes the bootstrap's import specifier, which is
	// generated JavaScript text and therefore uses `/` on every host.
	let Entry = Spatial::Path::Slash::Fn(&Source.to_string_lossy());

	let mut Result = Hosted::Text::Builder::TextBuilderRow::New();

	Result
		.Text(&Bootstrap::Fn(Kind, &Entry, &[]))
		.Text("\n// Worker source\n")
		.Text(&Text);

	Write!(Output, Result.Finish());

	Ok(())
}

use std::path::Path;
