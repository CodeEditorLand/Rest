//! # Style::Compile::Struct

/// One compiled stylesheet.
pub struct Struct {
	/// The emitted CSS.
	pub Code:String,

	/// The source map; always `None` until the `sourcemap` feature is enabled.
	pub Map:Option<String>,
}

use Syntactic::TypeScript::Oxc::Css::{
	stylesheet::{MinifyOptions, ParserOptions, PrinterOptions, StyleSheet},
	targets::Targets,
};
