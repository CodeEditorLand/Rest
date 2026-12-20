//! # Style::Compile: CSS compiled by a Rust provider
//!
//! ## Contract
//!
//! - `Struct`: one compiled stylesheet - `Code` (the emitted CSS) and `Map`
//!   (always `None` today).
//! - `Fn(<Text>, <Minify>, <Targets>) -> Result<Struct, Vec<String>>`: parses
//!   one stylesheet with lightningcss, optionally minifies it, and prints it
//!   with `Targets`; `Minify` sets both the minify pass and the printer's
//!   `minify` flag.
//! - `MUST` return the printer's code, never an empty sheet on failure
//!   (mechanism: `Result<_, Vec<String>>`).
//! - Refuses a parse, minify or print error as `Err` with the cause (mechanism:
//!   `Result<_, Vec<String>>`).
//!
//! ## Limits
//!
//! - `Map` is always `None`: lightningcss exposes a source map only with its
//!   `sourcemap` feature enabled, and this build does not enable it.
//! - `Targets` affects the printer only; parsing uses
//!   `ParserOptions::default()`.
//!
//! Because: OXC has no CSS support, and lightningcss parses, transforms and
//! prints a stylesheet in one crate.

use lightningcss::{
	stylesheet::{MinifyOptions, ParserOptions, PrinterOptions, StyleSheet},
	targets::Targets,
};

/// One compiled stylesheet.
pub struct Struct {

	/// The emitted CSS.
	pub Code:String,

	/// The source map; always `None` until the `sourcemap` feature is enabled.
	pub Map:Option<String>,
}

/// Compile one stylesheet.
///
/// `Targets` decides how much has to be lowered: with no targets the printer
/// assumes modern engines and leaves nesting intact, and with an older set it
/// flattens it. That is a property of the output, not of the parse, which is
/// why it lives on the printer's options.
///
/// # Errors
///
/// Returns one message when the stylesheet cannot be parsed, minified or
/// printed.
pub fn Fn(
	Text:&str,

	Minify:bool,

	Targets:Targets,
) -> Result<Struct, Vec<String>> {

	let mut Sheet = StyleSheet::parse(Text, ParserOptions::default())
		.map_err(|Cause| vec![format!("CSS parse error: {}", Cause)])?;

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

	// `lightningcss` exposes a source map only with its `sourcemap` feature
	// enabled; without it the printer returns code, CSS-module exports and
	// references, and nothing else. The field stays in the record so enabling
	// the feature later is a one-line change here rather than a new shape.
	Ok(Struct { Code:Printed.code, Map:None })
}
