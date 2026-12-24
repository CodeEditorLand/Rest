//! # Rewrite::Shapes::Drag::JSON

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


/// One selector list as a JSON array of strings.
pub(crate) fn Fn(List:&[String]) -> String {
	serde_json::to_string(List).unwrap_or_else(|_| String::from("[]"))
}
