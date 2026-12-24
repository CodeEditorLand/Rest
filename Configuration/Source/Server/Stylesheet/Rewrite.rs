//! # Server::Stylesheet::Rewrite

use lightningcss::stylesheet::ParserOptions;
use lightningcss::stylesheet::PrinterOptions;
use lightningcss::stylesheet::StyleSheet;
use lightningcss::values::url::Url as CssUrl;
use lightningcss::visit_types;
use lightningcss::visitor::Visit;
use lightningcss::visitor::VisitTypes;
use lightningcss::visitor::Visitor;

use crate::Server::File;
use crate::Layout;
use crate::Server::Stylesheet::Prefix::Fn as Prefix;
use crate::Server::Stylesheet::Prefixer::Struct as Prefixer;


/// Rewrite the relative `url(...)` references in a stylesheet so they still
/// resolve from the bundle's location.
///
/// # Errors
///
/// Returns an error when lightningcss cannot parse, visit or print the sheet.
pub(crate) fn Fn(Body:&str, Prefix:&str) -> anyhow::Result<String> {
	let mut Sheet = StyleSheet::parse(Body, ParserOptions::default())
		.map_err(|Cause| anyhow::anyhow!("CSS parse error: {}", Cause))?;

	Sheet
		.visit(&mut Prefixer { Prefix:Prefix.to_string() })
		.map_err(|Cause| anyhow::anyhow!("CSS visit error: {}", Cause))?;

	let Printed = Sheet
		.to_css(PrinterOptions::default())
		.map_err(|Cause| anyhow::anyhow!("CSS print error: {}", Cause))?;

	Ok(Printed.code)
}
