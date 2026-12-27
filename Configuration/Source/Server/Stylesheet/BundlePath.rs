//! # Server::Stylesheet::BundlePath

/// The stylesheet bundle's own path, so the walk can exclude it.
pub fn Fn(Out:&str) -> std::path::PathBuf {
	std::path::Path::new(Out).join("vs/code/browser/workbench/workbench.css")
}

use Syntactic::TypeScript::Oxc::CSS::{
	stylesheet::{ParserOptions, PrinterOptions, StyleSheet},
	values::url::Url as CSSURL,
	visit_types,
	visitor::{Visit, VisitTypes, Visitor},
};

use crate::{Layout, Server::File};
