//! # Server::Stylesheet::Prefixer: prefixes every relative `url()` with the bundle-relative path

/// Prefixes every relative `url()` with the bundle-relative path.
pub(crate) struct StylesheetPrefixer {
	/// The bundle-relative prefix for the sheet being rewritten.
	pub(crate) Prefix: String,
}

#[path = "Prefixer/ImplVisitor.rs"]
pub mod ImplVisitor;

#[path = "Prefixer/Normalise.rs"]
pub mod Normalise;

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
