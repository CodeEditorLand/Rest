//! # Server::Stylesheet: the one stylesheet bundle the workbench page links
//!
//! ## Contract
//!
//! - `BundlePath(<Out>) -> PathBuf`: the bundle's own path,
//!   `<Out>/vs/code/browser/workbench/workbench.css`.
//! - `Fn(&Layout::Struct) -> anyhow::Result<usize>`: collects every `.css` file
//!   under `<Target>/<Out>/vs` through `Server::File::Fn`, excludes the bundle
//!   itself, sorts by path, concatenates each sheet under a `/* <path> */`
//!   comment (the path slash-normalised), and rewrites every relative
//!   `url(...)` so it resolves from the bundle's directory; returns the number
//!   of sheets.
//! - `MUST` sort the sheets, so the bundle is a function of the tree rather
//!   than of the walk order (mechanism: `Sheets.sort()`).
//! - `MUST` exclude the bundle from its own input (mechanism: the `Each !=
//!   &BundlePath(&Out)` filter).
//! - `MUST NOT` rewrite a `url(...)` that starts with `data:`, `http` or `/`
//!   (mechanism: the `Absolute` match in `Prefixer::visit_url`).
//! - Refuses a CSS parse, visit or print error as `Err`, and a sheet read or
//!   write failure as `Err` (mechanism: `anyhow::Result` and `?`).
//!
//! ## Limits
//!
//! - Rewrites `url(...)` through lightningcss's visitor rather than scanning
//!   the text; a comment or string containing `url(` is not a value.
//! - The rewritten sheets are re-printed by lightningcss, so their formatting
//!   is the printer's, not the source's.
//! - Does not resolve or copy the files a `url(...)` names.
//!
//! Cohesive mechanism: `BundlePath` and `Fn` share one bundle location - the
//! path `Fn` writes is the path it must exclude from its own input.
//!
//! Implementation detail: `Rewrite`, `Prefixer` and `Prefix` are private
//! helpers used only by `Fn`.

use lightningcss::{
	stylesheet::{ParserOptions, PrinterOptions, StyleSheet},
	values::url::Url as CssUrl,
	visit_types,
	visitor::{Visit, VisitTypes, Visitor},
};

use super::File;
use crate::Layout;

/// The stylesheet bundle's own path, so the walk can exclude it.
pub fn BundlePath(Out:&str) -> std::path::PathBuf {
	std::path::Path::new(Out).join("vs/code/browser/workbench/workbench.css")
}

/// Write the stylesheet bundle the workbench page links.
///
/// # Errors
///
/// Returns an error when a sheet cannot be read, the bundle cannot be written,
/// or a sheet cannot be parsed, visited or printed.
pub fn Fn(Paths:&Layout::Struct) -> anyhow::Result<usize> {
	let Out = Join!(Paths.Target, Paths.Out);

	let mut Sheets:Vec<std::path::PathBuf> = File::Fn(&Out, "css")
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

	let mut Bundle = Hosted::Text::Builder::New();

	let Home = std::path::Path::new(&Out).join("vs/code/browser/workbench");

	for Each in &Sheets {
		let Text = Read!(Each);

		let Directory = Each.parent().unwrap_or(std::path::Path::new("."));

		let mut Comment = Hosted::Text::Builder::New();

		let Label = Each.to_string_lossy().replace('\\', "/");

		Comment.Text("/* ").Text(&Label).Text(" */");

		Bundle.Line("");

		Bundle.Text(&Hosted::Line::End(&Comment.Finish()));

		Bundle.Text(&Rewrite(&Text, &Prefix(&Home, Directory))?);
	}

	Write!(BundlePath(&Out), Bundle.Finish());

	Ok(Sheets.len())
}

/// Rewrite the relative `url(...)` references in a stylesheet so they still
/// resolve from the bundle's location.
///
/// # Errors
///
/// Returns an error when lightningcss cannot parse, visit or print the sheet.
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
	/// The bundle-relative prefix for the sheet being rewritten.
	Prefix:String,
}

impl<'i> Visitor<'i> for Prefixer {
	type Error = std::convert::Infallible;

	fn visit_types(&self) -> VisitTypes { visit_types!(URLS) }

	fn visit_url(&mut self, URL:&mut CssUrl<'i>) -> Result<(), Self::Error> {
		let Text = URL.url.as_ref();

		if !(Text.starts_with("data:")
			|| Text.starts_with("http")
			|| Text.starts_with('/'))
		{
			let mut Joined = Hosted::Text::Builder::New();

			Joined.Text(&self.Prefix).Text(Text.trim_start_matches("./"));

			URL.url = Joined.Finish().into();
		}

		Ok(())
	}
}

/// The relative path from one directory to another, with a trailing slash.
fn Prefix(From:&std::path::Path, To:&std::path::Path) -> String {
	let A:Vec<_> = From.components().collect();

	let B:Vec<_> = To.components().collect();

	let Shared = A.iter().zip(B.iter()).take_while(|(X, Y)| X == Y).count();

	let mut Out = Hosted::Text::Builder::New();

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
