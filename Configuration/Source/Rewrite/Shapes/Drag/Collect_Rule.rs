//! # Rewrite::Shapes::Drag::Collect_Rule


/// Collect one style rule's selectors into the bucket its declaration names.
pub(crate) fn Fn(Style:&StyleRule<'_>, Out:&mut Selectors) {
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
use crate::Rewrite::Shapes::Drag::Region_Value::Fn as Region_Value;
