//! # Rewrite::Shapes::Drag::Region_Value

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


/// The `-webkit-app-region` value of a style rule, when it declares one.
pub(crate) fn Fn(Style:&StyleRule<'_>) -> Option<&'static str> {
	let Declarations = Style
		.declarations
		.declarations
		.iter()
		.chain(Style.declarations.important_declarations.iter());

	for Declaration in Declarations {
		let Custom = match Declaration {
			Property::Custom(Each) => Each,

			_ => {
				continue;
			},
		};

		if !(match &Custom.name {
			CustomPropertyName::Unknown(Ident) => Ident.0.as_ref(),

			_ => {
				continue;
			},
		})
		.eq_ignore_ascii_case("-webkit-app-region")
		{
			continue;
		}

		match (match Property::Custom(Custom.clone())
			.value_to_css_string(PrinterOptions::default())
		{
			Ok(Each) => Each,

			Err(_) => {
				continue;
			},
		})
		.trim()
		.to_ascii_lowercase()
		.as_str()
		{
			"drag" => {
				return Some("drag");
			},

			"no-drag" => {
				return Some("no-drag");
			},

			_ => {},
		}
	}

	None
}
