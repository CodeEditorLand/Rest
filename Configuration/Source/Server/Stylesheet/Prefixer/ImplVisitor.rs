//! # Server::Stylesheet::Prefixer::ImplVisitor: Visitor for Struct

impl<'i> Visitor<'i> for StylesheetPrefixer {

	type Error = std::convert::Infallible;

	fn visit_types(&self) -> VisitTypes { visit_types!(URLS) }

	fn visit_url(&mut self, URL:&mut CSSURL<'i>) -> Result<(), Self::Error> {
		let Text = URL.url.as_ref();

		if Text.starts_with("data:")

			|| Text.starts_with("http")

			|| Text.starts_with("//")

		{
			return Ok(());
		}

		if Text.starts_with('/') {
			let Normalised = Normalise(Text);

			if Normalised != Text {
				URL.url = Normalised.into();
			}

			return Ok(());
		}

		let mut Joined = Hosted::Text::Builder::TextBuilderRow::New();

		Joined.Text(&self.Prefix).Text(Text.trim_start_matches("./"));

		// The upstream sheets write `../../../media/<file>` relative to their
		// own directory; after the prefix is joined the `..` segments cancel
		// against that directory. Emit the collapsed path so the staged URL
		// names the asset directly instead of relying on every consumer to
		// normalise dot segments.
		URL.url = Normalise(&Joined.Finish()).into();

		Ok(())
	}
}

use Syntactic::TypeScript::Oxc::CSS::{
	stylesheet::{ParserOptions, PrinterOptions, StyleSheet},
	values::url::Url as CSSURL,
	visit_types,
	visitor::{Visit, VisitTypes, Visitor},
};

use crate::{
	Layout,
	Server::{File, Stylesheet::Prefix::Fn as Prefix},
};

use super::{Normalise::Fn as Normalise, StylesheetPrefixer};
