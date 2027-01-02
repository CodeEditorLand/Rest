//! # Rewrite::Shapes::Drag::Drag_Token: the placeholder `Rewrite::Shapes::Program` renders the drag selector list into

/// The placeholder `Rewrite::Shapes::Program` renders the drag selector list
/// into.
pub const Const: &str = "__LAND_DRAG_SELECTORS__";

use std::path::{Path, PathBuf};

use Syntactic::TypeScript::Oxc::CSS::{
	properties::{Property, custom::CustomPropertyName},
	rules::{CssRule, CssRuleList, style::StyleRule},
	stylesheet::{ParserOptions, PrinterOptions, StyleSheet},
	traits::ToCss,
};
