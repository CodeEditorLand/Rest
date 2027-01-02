//! # Rewrite::Shapes::Drag::Visit_Rules: visit every rule in a list, descending into at-rule bodies

/// Visit every rule in a list, descending into at-rule bodies.
pub(crate) fn Fn(Rules: &CssRuleList<'_>, Out: &mut Selectors) {
	for Rule in &Rules.0 {
		match Rule {
			CssRule::Style(Style) => {
				Collect_Rule(Style, Out);

				Fn(&Style.rules, Out);
			},

			CssRule::Media(Media) => {
				Fn(&Media.rules, Out);
			},

			CssRule::Supports(Supports) => {
				Fn(&Supports.rules, Out);
			},

			CssRule::LayerBlock(Layer) => {
				Fn(&Layer.rules, Out);
			},

			CssRule::Container(Container) => {
				Fn(&Container.rules, Out);
			},

			CssRule::Scope(Scope) => {
				Fn(&Scope.rules, Out);
			},

			CssRule::StartingStyle(Starting) => {
				Fn(&Starting.rules, Out);
			},

			CssRule::MozDocument(Document) => {
				Fn(&Document.rules, Out);
			},

			CssRule::Nesting(Nesting) => {
				Collect_Rule(&Nesting.style, Out);

				Fn(&Nesting.style.rules, Out);
			},

			_ => {},
		}
	}
}

use std::path::{Path, PathBuf};

use Syntactic::TypeScript::Oxc::CSS::{
	properties::{Property, custom::CustomPropertyName},
	rules::{CssRule, CssRuleList, style::StyleRule},
	stylesheet::{ParserOptions, PrinterOptions, StyleSheet},
	traits::ToCss,
};

use crate::Rewrite::Shapes::Drag::{
	Collect_Rule::Fn as Collect_Rule,
	Selectors::DragSelectors as Selectors,
};
