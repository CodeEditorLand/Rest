//! # Server::Stylesheet::BundlePath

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


/// The stylesheet bundle's own path, so the walk can exclude it.
pub fn Fn(Out:&str) -> std::path::PathBuf {
	std::path::Path::new(Out).join("vs/code/browser/workbench/workbench.css")
}
