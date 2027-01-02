//! # Style::Compile::Struct: one compiled stylesheet

/// One compiled stylesheet.
pub struct StyleCompileRow {
	/// The emitted CSS.
	pub Code: String,

	/// The source map; always `None` until the `sourcemap` feature is enabled.
	pub Map: Option<String>,
}

use Syntactic::TypeScript::Oxc::CSS::{
	stylesheet::{MinifyOptions, ParserOptions, PrinterOptions, StyleSheet},
	targets::Targets,
};
