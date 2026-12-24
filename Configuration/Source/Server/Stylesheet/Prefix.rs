//! # Server::Stylesheet::Prefix


/// The relative path from one directory to another, with a trailing slash.
pub(crate) fn Fn(From:&std::path::Path, To:&std::path::Path) -> String {
	let A:Vec<_> = From.components().collect();

	let B:Vec<_> = To.components().collect();

	let Shared = A.iter().zip(B.iter()).take_while(|(X, Y)| X == Y).count();

	let mut Out = Hosted::Text::Builder::Struct::New();

	for _ in Shared..A.len() {
		Out.Text("../");
	}

	for Each in &B[Shared..] {
		Out.Text(&Each.as_os_str().to_string_lossy());

		Out.Char('/');
	}

	let Out = Out.Finish();

	match Out.is_empty() {
		true => "./".to_string(),

		false => Out,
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
