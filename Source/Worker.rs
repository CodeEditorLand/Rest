//! # Worker: one worker file wrapped for its context
//!
//! ## What this is
//!
//! The worker entry answer and its relations: the bootstrap that wraps a
//! worker, the detection that finds one, the kind it is, and the facts a
//! detected worker carries.
//!
//! ## Why it exists
//!
//! A worker is a JavaScript file with a context around it. Compiling one is
//! reading it, prepending the bootstrap its kind needs, and writing the
//! result - one function, with the three pieces as relations.
//!
//! ## What it refuses
//!
//! - A second compilation: the worker's own TypeScript is compiled by
//!   `Compiler::Struct::Compile` first; this pass wraps the result.
//! - A silent missing source: a source that cannot be read is an error.
//! - A bootstrap without a kind: the kind decides the wrapper.

pub mod Bootstrap;
pub mod Detect;
pub mod Info;
pub mod Kind;

use std::path::Path;

/// Wrap one worker source for its context and write the output.
pub fn Fn(
	Source:&Path,
	Output:&Path,
	Kind:&Kind::Enum,
) -> anyhow::Result<()> {
	let Text = std::fs::read_to_string(Source)?;

	let mut Result = Bootstrap::Fn(Kind, &Source.to_string_lossy(), &[]);

	Result.push_str("\n// Worker source\n");

	Result.push_str(&Text);

	match Output.parent() {
		Some(Parent) => {
			std::fs::create_dir_all(Parent)?;
		},

		None => {},
	}

	std::fs::write(Output, Result)?;

	Ok(())
}
