//! # Rewrite::Shapes::Drag::No_Drag_Token: the `__LAND_NO_DRAG_SELECTORS__` placeholder the program replaces with the no-drag selector list

/// The placeholder `Rewrite::Shapes::Program` renders the no-drag selector list
/// into.
pub const Const: &str = "__LAND_NO_DRAG_SELECTORS__";

use std::path::{Path, PathBuf};

use Syntactic::TypeScript::Oxc::CSS::{
	properties::{Property, custom::CustomPropertyName},
	rules::{CssRule, CssRuleList, style::StyleRule},
	stylesheet::{ParserOptions, PrinterOptions, StyleSheet},
	traits::ToCss,
};
