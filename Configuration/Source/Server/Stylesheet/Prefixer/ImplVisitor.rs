//! # Server::Stylesheet::Prefixer::ImplVisitor: Visitor for Struct


impl<'i> Visitor<'i> for Struct {
	type Error = std::convert::Infallible;

	fn visit_types(&self) -> VisitTypes { visit_types!(URLS) }

	fn visit_url(&mut self, URL:&mut CssUrl<'i>) -> Result<(), Self::Error> {
		let Text = URL.url.as_ref();

		if !(Text.starts_with("data:")
			|| Text.starts_with("http")
			|| Text.starts_with('/'))
		{
			let mut Joined = Hosted::Text::Builder::Struct::New();

			Joined.Text(&self.Prefix).Text(Text.trim_start_matches("./"));

			URL.url = Joined.Finish().into();
		}

		Ok(())
	}
}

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
use super::Struct;
