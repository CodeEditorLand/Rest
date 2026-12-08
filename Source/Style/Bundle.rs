//! # Style::Bundle: many stylesheets in, one out
//!
//! ## What this is
//!
//! Follows `@import` from one entry file, parses every reachable stylesheet in
//! parallel, deduplicates the ones imported twice, and prints a single sheet.
//!
//! ## Why it exists
//!
//! Compiling one file at a time costs a parse per file and a process per file
//! when the caller is a build step. `lightningcss`'s bundler does the first
//! properly - its own documentation calls the load-and-parse phase parallel -
//! and gives the caller one artifact instead of N, which is what removes the
//! per-file overhead rather than hiding it.
//!
//! ## What it refuses
//!
//! - A guessed resolution: `@import` is resolved by the bundler's filesystem
//!   provider, and a missing file is an error rather than a dropped rule.
//! - A silent failure: parse, bundle and print errors are returned as strings.

use std::path::Path;

use lightningcss::{
	bundler::{Bundler, FileProvider},
	stylesheet::{MinifyOptions, ParserOptions, PrinterOptions},
	targets::Targets,
};

use super::Compile;

/// Compile one entry stylesheet and everything it imports.
pub fn Fn(
	Entry:&Path,

	Minify:bool,

	Targets:Targets,
) -> Result<Compile::Compiled, Vec<String>> {
	let Files = FileProvider::new();

	let mut Bundler = Bundler::new(&Files, None, ParserOptions::default());

	let mut Sheet = Bundler.bundle(Entry).map_err(|Cause| {
		vec![format!("CSS bundle error in {}: {}", Entry.display(), Cause)]
	})?;

	if Minify {
		Sheet
			.minify(MinifyOptions::default())
			.map_err(|Cause| vec![format!("CSS minify error: {}", Cause)])?;
	}

	let Printed = Sheet
		.to_css(PrinterOptions {
			minify:Minify,

			targets:Targets,

			..PrinterOptions::default()
		})
		.map_err(|Cause| vec![format!("CSS print error: {}", Cause)])?;

	Ok(Compile::Compiled { Code:Printed.code, Map:None })
}
