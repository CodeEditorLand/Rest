//! # Rewrite::Shapes::Drag::Region_Value: the `-webkit-app-region` or unprefixed `app-region` value of a style rule, when it declares one

/// The `-webkit-app-region` or unprefixed `app-region` value of a style rule,
/// when it declares one.
pub(crate) fn Fn(Style: &StyleRule<'_>) -> Option<&'static str> {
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

		let Name = match &Custom.name {
			CustomPropertyName::Unknown(Ident) => Ident.0.as_ref(),

			_ => {
				continue;
			},
		};

		if !(Name.eq_ignore_ascii_case("-webkit-app-region")
			|| Name.eq_ignore_ascii_case("app-region"))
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

use std::path::{Path, PathBuf};

use Syntactic::TypeScript::Oxc::CSS::{
	properties::{Property, custom::CustomPropertyName},
	rules::{CssRule, CssRuleList, style::StyleRule},
	stylesheet::{ParserOptions, PrinterOptions, StyleSheet},
	traits::ToCss,
};
