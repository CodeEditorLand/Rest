//! # Rewrite::Shapes::Drag::Collect_Rule: collect one style rule's selectors into the bucket its declaration names

/// Collect one style rule's selectors into the bucket its declaration names.
pub(crate) fn Fn(Style: &StyleRule<'_>, Out: &mut Selectors) {
	let Value = match Region_Value(Style) {
		Some(Each) => Each,

		None => {
			return;
		},
	};

	for Selector in &Style.selectors.0 {
		let Text = match Selector.to_css_string(PrinterOptions::default()) {
			Ok(Each) => Each,

			Err(_) => {
				continue;
			},
		};

		let Bucket = match Value {
			"drag" => &mut Out.Drag,

			_ => &mut Out.NoDrag,
		};

		if !Bucket.contains(&Text) {
			Bucket.push(Text);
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
	Region_Value::Fn as Region_Value,
	Selectors::DragSelectors as Selectors,
};
