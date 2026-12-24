//! # Style::Compile::Struct

use lightningcss::stylesheet::MinifyOptions;
use lightningcss::stylesheet::ParserOptions;
use lightningcss::stylesheet::PrinterOptions;
use lightningcss::stylesheet::StyleSheet;
use lightningcss::targets::Targets;


/// One compiled stylesheet.
pub struct Struct {
	/// The emitted CSS.
	pub Code:String,

	/// The source map; always `None` until the `sourcemap` feature is enabled.
	pub Map:Option<String>,
}
