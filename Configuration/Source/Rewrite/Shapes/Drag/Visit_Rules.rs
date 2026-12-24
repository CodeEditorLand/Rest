//! # Rewrite::Shapes::Drag::Visit_Rules


/// Visit every rule in a list, descending into at-rule bodies.
pub(crate) fn Fn(Rules:&CssRuleList<'_>, Out:&mut Selectors) {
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
use crate::Rewrite::Shapes::Drag::Selectors::Struct as Selectors;
use crate::Rewrite::Shapes::Drag::Collect_Rule::Fn as Collect_Rule;
