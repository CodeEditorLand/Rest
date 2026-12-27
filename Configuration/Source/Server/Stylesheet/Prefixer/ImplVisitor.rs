//! # Server::Stylesheet::Prefixer::ImplVisitor: Visitor for Struct

impl<'i> Visitor<'i> for Struct {
	type Error = std::convert::Infallible;

	fn visit_types(&self) -> VisitTypes { visit_types!(URLS) }

	fn visit_url(&mut self, URL:&mut CSSURL<'i>) -> Result<(), Self::Error> {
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

use Syntactic::TypeScript::Oxc::Css::{
	stylesheet::{ParserOptions, PrinterOptions, StyleSheet},
	values::url::Url as CSSURL,
	visit_types,
	visitor::{Visit, VisitTypes, Visitor},
};

use crate::{
	Layout,
	Server::{File, Stylesheet::Prefix::Fn as Prefix},
};
use super::Struct;
