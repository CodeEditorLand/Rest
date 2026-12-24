//! # Rewrite::Shapes::Drag::Selectors

use std::path::Path;
use std::path::PathBuf;

use lightningcss::properties::Property;
use lightningcss::properties::custom::CustomPropertyName;
use lightningcss::rules::CssRule;
use lightningcss::rules::CssRuleList;
use lightningcss::rules::style::StyleRule;
use lightningcss::stylesheet::ParserOptions;
use lightningcss::stylesheet::PrinterOptions;
use lightningcss::stylesheet::StyleSheet;
use lightningcss::traits::ToCss;


/// The selector lists extracted from the tree's CSS.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Struct {
	/// Selectors whose rule declares `-webkit-app-region: drag`.
	pub Drag:Vec<String>,

	/// Selectors whose rule declares `-webkit-app-region: no-drag`.
	pub NoDrag:Vec<String>,
}
