//! # Build: the walk's per-entry build
//!
//! ## Contract
//!
//! - `Fn(&str, Option<&str>) -> Result<BBTreeMap<u64, (String, String)>,
//!   Box<dyn Error>>`: the operation the walk calls once per entry; compiles
//!   one TypeScript file with `Compiler::Struct::Compile` and returns a
//!   one-entry map keyed by a hash of the source path, whose value is `(source
//!   path, emitted path)`.
//! - `MUST` write the emitted JavaScript with the default compiler options
//!   (`Configuration::Request::Compiler::Struct::default`); the `compile` verb
//!   is the one that takes explicit compiler flags.
//! - `MUST` place the output under `Output` when one is given, mirroring the
//!   source's path relative to the working directory, and beside the source
//!   (extension replaced by `.js`) when `Output` is `None` or empty.
//! - Refuses an entry that is not a file with an empty map: the walk may hand
//!   over a directory that matched the suffix, and it compiles nothing.
//! - Refuses a read or compile failure as `Err` naming the source (mechanism:
//!   the compiler's `anyhow` error converted to a boxed error).
//!
//! ## Limits
//!
//! - It compiles one file per call; a directory walk is the caller's job.
//! - It does not consult the store's fold rules or product policy; those are
//!   applied to a tree by `Apply::Defines::Fn` and `Apply::Configured::Fn`.
//! - The `compile` verb does not use this path; it goes through
//!   `Compiler::Lifecycle::Run::Fn::Fn`.

/// Build one entry and return the result map.
///
/// # Errors
///
/// Returns an error when the source cannot be read or compiled.
pub async fn Fn(
	Entry:&str,

	Output:Option<&str>,
) -> Result<BBTreeMap<u64, (String, String)>, Box<dyn std::error::Error>> {

	let Source = Path::new(Entry);

	if !Source.is_file() {
		return Ok(BBTreeMap::new());
	}

	let Destination = match Output {
		Some(Directory) if !Directory.is_empty() => {
			let Absolute = std::path::absolute(Source)?;

			let Relative = match std::env::current_dir() {
				Ok(Cwd) => {
					match Absolute.strip_prefix(&Cwd) {
						Ok(Each) => Each.to_path_buf(),

						Err(_) => {
							PathBuf::from(Source.file_name().ok_or_else(
								|| {
									std::io::Error::other(format!(
										"{}: no file name",

										Source.display()
									))
								},
							)?)
						},
					}
				},

				Err(_) => {
					PathBuf::from(Source.file_name().ok_or_else(|| {
						std::io::Error::other(format!(
							"{}: no file name",

							Source.display()
						))
					})?)
				},
			};

			Path::new(Directory).join(Relative).with_extension("js")
		},

		_ => Source.with_extension("js"),
	};

	let Text = std::fs::read_to_string(Source).map_err(|Cause| {
		std::io::Error::other(format!(
			"Cannot read {}: {Cause}",

			Source.display()
		))
	})?;

	let Compiler = Compiler::Struct::Fn(
		Configuration::Request::Compiler::Struct::default(),
	);

	let Produced = Compiler
		.Compile(Entry, Text, &Destination)
		.map_err(|Cause| std::io::Error::other(format!("{Cause}")))?;

	let mut Hasher = DefaultHasher::new();

	Entry.hash(&mut Hasher);

	let mut Built:BBTreeMap<u64, (String, String)> = BBTreeMap::new();

	let _ = Built.insert(Hasher.finish(), (Entry.to_string(), Produced));

	Ok(Built)
}

use std::{
	collections::hash_map::DefaultHasher,
	hash::{Hash, Hasher},
	path::{Path, PathBuf},
};

use bbtree::BBTreeMap;

use crate::{Compiler, Configuration};
