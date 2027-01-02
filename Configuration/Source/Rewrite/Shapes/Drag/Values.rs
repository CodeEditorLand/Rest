//! # Rewrite::Shapes::Drag::Values: the drag and no-drag selector JSON values the program substitutes for the `Drag` payload placeholders

/// The placeholder values `Rewrite::Shapes::Program` renders the `Drag` payload
/// with.
pub fn Fn(Selectors: &Selectors) -> [(&'static str, String); 2] {
	[
		(Drag_Token, JSON(&Selectors.Drag)),
		(No_Drag_Token, JSON(&Selectors.NoDrag)),
	]
}

use std::path::{Path, PathBuf};

use Syntactic::TypeScript::Oxc::CSS::{
	properties::{Property, custom::CustomPropertyName},
	rules::{CssRule, CssRuleList, style::StyleRule},
	stylesheet::{ParserOptions, PrinterOptions, StyleSheet},
	traits::ToCss,
};

use crate::Rewrite::Shapes::Drag::{
	Drag_Token::Const as Drag_Token,
	JSON::Fn as JSON,
	No_Drag_Token::Const as No_Drag_Token,
	Selectors::DragSelectors as Selectors,
};
