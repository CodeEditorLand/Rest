//! # Server::Stylesheet::Prefixer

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


/// Prefixes every relative `url()` with the bundle-relative path.
pub(crate) struct Struct {
	/// The bundle-relative prefix for the sheet being rewritten.
	Prefix:String,
}

pub mod ImplVisitor;
