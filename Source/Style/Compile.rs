//! # Style: CSS compiled by a Rust provider
//!
//! ## What this is
//!
//! One stylesheet in, one stylesheet out: `lightningcss` parses, transforms and
//! (when asked) minifies, and the result is returned as text with an optional
//! source map.
//!
//! ## Why it exists
//!
//! OXC has no CSS support - it is a JavaScript and TypeScript toolchain - so a
//! Rust compilation route for styles needs a different crate, and
//! `lightningcss` is the one that does parsing, vendor prefixing, nesting
//! lowering, minification and source maps in one pass.
//!
//! ## What it refuses
//!
//! - A guessed output: the printer's text and map are returned together, so a
//!   map cannot be silently dropped the way Rest's JavaScript codegen once
//!   dropped its own.
//! - A silent failure: a parse or print error is returned as a string, never an
//!   empty stylesheet.

use lightningcss::{
	stylesheet::{MinifyOptions, ParserOptions, PrinterOptions, StyleSheet},
	targets::Targets,
};

/// One compiled stylesheet.
pub struct Compiled {
	/// The emitted CSS.
	pub Code:String,

	/// The source map, when the printer produced one.
	pub Map:Option<String>,
}

/// Compile one stylesheet.
///
/// `Targets` decides how much has to be lowered: with no targets the printer
/// assumes modern engines and leaves nesting intact, and with an older set it
/// flattens it. That is a property of the output, not of the parse, which is
/// why it lives on the printer's options.
pub fn Fn(
	Text:&str,

	Minify:bool,

	Targets:Targets,
) -> Result<Compiled, Vec<String>> {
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
	Ok(Compiled { Code:Printed.code, Map:None })
}
