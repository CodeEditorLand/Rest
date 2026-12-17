//! # Server::Stylesheet: the one stylesheet bundle the workbench page links
//!
//! ## What this is
//!
//! Concatenates the tree's stylesheets in path order into
//! `vs/code/browser/workbench/workbench.css`, rewriting each relative
//! `url(...)` so it still resolves from the bundle's location.
//!
//! ## Why it exists
//!
//! Upstream's gulp build produces the bundle the page links; the compile
//! cannot. A sheet at `vs/base/browser/ui/codicons/codicon/codicon.css` says
//! `url("./codicon.ttf")`, meaning its own directory. Concatenated into
//! `vs/code/browser/workbench/workbench.css`, that same text means a font in
//! the workbench directory - so every icon in the product points at a file
//! that is not there.
//!
//! ## What it refuses
//!
//! - A character scan for `url(`: only the parser knows which `url()` is a
//!   value, which is inside a comment or a string, and how a quoted or escaped
//!   url is delimited. The rewriting is a lightningcss visitor.
//! - A rewritten absolute or data URL: left alone.
//! - A walk order: the bundle is a function of the tree, so sheets are sorted.

use lightningcss::{
	stylesheet::{ParserOptions, PrinterOptions, StyleSheet},
	values::url::Url as CssUrl,
	visit_types,
	visitor::{Visit, VisitTypes, Visitor},
};

use super::Files;
use crate::Layout;

/// The stylesheet bundle's own path, so the walk can exclude it.
pub fn BundlePath(Out:&str) -> std::path::PathBuf {
	std::path::Path::new(Out).join("vs/code/browser/workbench/workbench.css")
}

/// Write the stylesheet bundle the workbench page links.
pub fn Fn(Paths:&Layout::Struct) -> anyhow::Result<usize> {
	let Out = Join!(Paths.Target, Paths.Out);

	let mut Sheets:Vec<std::path::PathBuf> = Files::Fn(&Out, "css")
		.map(|Each| Each.path().to_path_buf())
		// The bundle is one of the tree's stylesheets by the time this runs
		// again, so without this it is concatenated into itself and every
		// run grows the file and duplicates its `@font-face` blocks - the
		// sheet count crept 560 -> 561 -> 565 across runs, and the stale
		// `url("./codicon.ttf")` text it carried made two of the three
		// codicon faces fail to load.
		.filter(|Each| Each != &BundlePath(&Out))
		.collect();

	// Path order, so the bundle is a function of the tree and not of the walk.
	Sheets.sort();

	let mut Bundle = String::new();

	let Home = std::path::Path::new(&Out).join("vs/code/browser/workbench");

	for Each in &Sheets {
		let Text = Read!(Each);

		let Directory = Each.parent().unwrap_or(std::path::Path::new("."));

		Bundle.push_str(&format!("\n/* {} */\n", Each.display()));

		Bundle.push_str(&Rewrite(&Text, &Prefix(&Home, Directory))?);
	}

	Write!(BundlePath(&Out), Bundle);

	Ok(Sheets.len())
}

/// Rewrite the relative `url(...)` references in a stylesheet so they still
/// resolve from the bundle's location.
fn Rewrite(Body:&str, Prefix:&str) -> anyhow::Result<String> {
	let mut Sheet = StyleSheet::parse(Body, ParserOptions::default())
		.map_err(|Cause| anyhow::anyhow!("CSS parse error: {}", Cause))?;

	Sheet
		.visit(&mut Prefixer { Prefix:Prefix.to_string() })
		.map_err(|Cause| anyhow::anyhow!("CSS visit error: {}", Cause))?;

	let Printed = Sheet
		.to_css(PrinterOptions::default())
		.map_err(|Cause| anyhow::anyhow!("CSS print error: {}", Cause))?;

	Ok(Printed.code)
}

/// Prefixes every relative `url()` with the bundle-relative path.
struct Prefixer {
	Prefix:String,
}

impl<'i> Visitor<'i> for Prefixer {
	type Error = std::convert::Infallible;

	fn visit_types(&self) -> VisitTypes { visit_types!(URLS) }

	fn visit_url(&mut self, URL:&mut CssUrl<'i>) -> Result<(), Self::Error> {
		let Text = URL.url.as_ref();

		let Absolute = Text.starts_with("data:")
			|| Text.starts_with("http")
			|| Text.starts_with('/');

		if !Absolute {
			URL.url =
				format!("{}{}", self.Prefix, Text.trim_start_matches("./"))
					.into();
		}

		Ok(())
	}
}

/// The relative path from one directory to another, with a trailing slash.
fn Prefix(From:&std::path::Path, To:&std::path::Path) -> String {
	let A:Vec<_> = From.components().collect();

	let B:Vec<_> = To.components().collect();

	let Shared = A.iter().zip(B.iter()).take_while(|(X, Y)| X == Y).count();

	let mut Out = String::new();

	for _ in Shared..A.len() {
		Out.push_str("../");
	}

	for Each in &B[Shared..] {
		Out.push_str(&Each.as_os_str().to_string_lossy());

		Out.push('/');
	}

	match Out.is_empty() {
		true => "./".to_string(),

		false => Out,
	}
}
