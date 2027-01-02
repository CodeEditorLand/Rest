//! # Rewrite::Shapes::Drag::JSON: one selector list as a JSON array of strings

/// One selector list as a JSON array of strings.
pub(crate) fn Fn(List: &[String]) -> String {
	serde_json::to_string(List).unwrap_or_else(|_| String::from("[]"))
}

use std::path::{Path, PathBuf};

use Syntactic::TypeScript::Oxc::CSS::{
	properties::{Property, custom::CustomPropertyName},
	rules::{CssRule, CssRuleList, style::StyleRule},
	stylesheet::{ParserOptions, PrinterOptions, StyleSheet},
	traits::ToCss,
};
