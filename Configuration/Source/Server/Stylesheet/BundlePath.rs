//! # Server::Stylesheet::BundlePath

/// The stylesheet bundle's own path, beside the compiled tree rather than
/// inside it.
///
/// Upstream's `out` tree carries only the individual module stylesheets;
/// the browser unit-test renderer preloads every `**/*.css` under `out`.
/// Writing the generated bundle into `out` makes it one of those modules,
/// so every rule is loaded twice and the concatenated copy (sorted by
/// path, not by the renderer's reversed `@import` insertion order) wins
/// late in the cascade. Keep the bundle as a sibling of `out` and let the
/// Rest server map the workbench stylesheet URL to `/workbench.css`.
pub fn Fn(Out:&str) -> std::path::PathBuf {

	let Root = std::path::Path::new(Out);

	let Parent = Root.parent().unwrap_or_else(|| std::path::Path::new("."));

	Parent.join("workbench.css")
}

use Syntactic::TypeScript::Oxc::CSS::{
	stylesheet::{ParserOptions, PrinterOptions, StyleSheet},
	values::url::Url as CSSURL,
	visit_types,
	visitor::{Visit, VisitTypes, Visitor},
};

use crate::{Layout, Server::File};
