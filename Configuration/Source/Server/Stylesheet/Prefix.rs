//! # Server::Stylesheet::Prefix: the relative path from one directory to another, with a trailing slash

/// The relative path from one directory to another, with a trailing slash.
pub(crate) fn Fn(From: &std::path::Path, To: &std::path::Path) -> String {
	let A: Vec<_> = From.components().collect();

	let B: Vec<_> = To.components().collect();

	let Shared = A.iter().zip(B.iter()).take_while(|(X, Y)| X == Y).count();

	let mut Out = Hosted::Text::Builder::TextBuilderRow::New();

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

use Syntactic::TypeScript::Oxc::CSS::{
	stylesheet::{ParserOptions, PrinterOptions, StyleSheet},
	values::url::Url as CSSURL,
	visit_types,
	visitor::{Visit, VisitTypes, Visitor},
};

use crate::{Layout, Server::File};
