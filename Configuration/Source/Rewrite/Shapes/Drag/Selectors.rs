//! # Rewrite::Shapes::Drag::Selectors: the selector lists extracted from the tree's CSS

/// The selector lists extracted from the tree's CSS.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct DragSelectors {
	/// Selectors whose rule declares `-webkit-app-region: drag` or
	/// `app-region: drag`.
	pub Drag: Vec<String>,

	/// Selectors whose rule declares `-webkit-app-region: no-drag` or
	/// `app-region: no-drag`.
	pub NoDrag: Vec<String>,
}

use std::path::{Path, PathBuf};

use Syntactic::TypeScript::Oxc::CSS::{
	properties::{Property, custom::CustomPropertyName},
	rules::{CssRule, CssRuleList, style::StyleRule},
	stylesheet::{ParserOptions, PrinterOptions, StyleSheet},
	traits::ToCss,
};
