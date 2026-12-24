//! # Style::Bundle: many stylesheets in, one out
//!
//! ## Contract
//!
//! - `Fn(<Entry>, <Minify>, <Targets>) -> Result<Compile::Struct::Struct,
//!   Vec<String>>`: bundles `<Entry>` and every stylesheet reachable through
//!   `@import` with `lightningcss`'s `Bundler` and `FileProvider`, deduplicates
//!   a sheet imported more than once, optionally minifies, and prints one sheet
//!   with `Map: None`.
//! - `MUST` resolve `@import` through the bundler's filesystem provider
//!   (mechanism: `Bundler::new(&FileProvider::new(), ...)`).
//! - Refuses a missing or unreadable `@import`, a minify error and a print
//!   error as `Err` (mechanism: `Result<_, Vec<String>>`).
//!
//! ## Limits
//!
//! - `Map` is always `None`: this module never asks the printer for a source
//!   map.
//! - `Targets` affects the printer only; it does not choose the parser's
//!   options.
//! - A missing `@import` file is an error rather than a dropped rule.
//!
//! Because: one artifact per entry removes the per-file parse and process
//! overhead of compiling one stylesheet at a time.




/// Compile one entry stylesheet and everything it imports.
///
/// # Errors
///
/// Returns one message when the bundle, minify or print step fails.
pub fn Fn(
	Entry:&Path,

	Minify:bool,

	Targets:Targets,
) -> Result<Compile::Struct::Struct, Vec<String>> {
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

	Ok(Compile::Struct::Struct { Code:Printed.code, Map:None })
}

use std::path::Path;

use lightningcss::bundler::Bundler;
use lightningcss::bundler::FileProvider;
use lightningcss::stylesheet::MinifyOptions;
use lightningcss::stylesheet::ParserOptions;
use lightningcss::stylesheet::PrinterOptions;
use lightningcss::targets::Targets;

use crate::Style::Compile;
