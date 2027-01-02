//! # Server::Stylesheet::Rewrite: rewrite the relative `url(...)` references in a stylesheet so they still resolve from the bundle's location

/// Rewrite the relative `url(...)` references in a stylesheet so they still
/// resolve from the bundle's location.
///
/// # Errors
///
/// Returns an error when lightningcss cannot parse, visit or print the sheet.
pub(crate) fn Fn(Body: &str, Prefix: &str) -> anyhow::Result<String> {
	let mut Sheet = StyleSheet::parse(Body, ParserOptions::default())
		.map_err(|Cause| anyhow::anyhow!("CSS parse error: {}", Cause))?;

	Sheet
		.visit(&mut Prefixer { Prefix: Prefix.to_string() })
		.map_err(|Cause| anyhow::anyhow!("CSS visit error: {}", Cause))?;

	let Printed = Sheet
		.to_css(PrinterOptions::default())
		.map_err(|Cause| anyhow::anyhow!("CSS print error: {}", Cause))?;

	Ok(Printed.code)
}

use Syntactic::TypeScript::Oxc::CSS::{
	stylesheet::{ParserOptions, PrinterOptions, StyleSheet},
	values::url::Url as CSSURL,
	visit_types,
	visitor::{Visit, VisitTypes, Visitor},
};

use crate::{
	Layout,
	Server::{
		File,
		Stylesheet::{
			Prefix::Fn as Prefix,
			Prefixer::StylesheetPrefixer as Prefixer,
		},
	},
};
