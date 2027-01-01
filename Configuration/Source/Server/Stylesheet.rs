//! # Server::Stylesheet: the one stylesheet bundle the workbench page links
//!
//! ## Contract
//!
//! - `BundlePath(<Out>) -> PathBuf`: the bundle's own path,
//!   `<Target>/workbench.css` (a sibling of the compiled tree, never inside it,
//!   so the browser unit-test renderer's `**/*.css` preload does not load the
//!   generated bundle beside the individual module stylesheets).
//! - `Fn(&Layout::RestLayoutRow) -> anyhow::Result<usize>`: collects every `.css` file
//!   under `<Target>/<Out>/vs` through `Server::File::Fn`, excludes the bundle
//!   itself, a stale in-tree copy at the legacy path
//!   `<Target>/<Out>/vs/code/browser/workbench/workbench.css` (removed so an
//!   additive rebuild does not keep a duplicate product stylesheet), and
//!   test-directory fixtures (upstream tests may carry binary or non-product
//!   CSS); sorts by path, concatenates each sheet under a `/* <path> */`
//!   comment (the path slash-normalised), and rewrites every relative
//!   `url(...)` so it resolves from the bundle's directory; returns the number
//!   of sheets.
//! - `MUST` sort the sheets, so the bundle is a function of the tree rather
//!   than of the walk order (mechanism: `Sheets.sort()`).
//! - `MUST` exclude the bundle and its legacy in-tree path from its own input
//!   (mechanism: the `Each != &BundlePath(&Out) && Each != &Legacy` filter and
//!   the `remove_file` of the legacy path before the walk).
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

#[path = "Stylesheet/BundlePath.rs"]
pub mod BundlePath;

#[path = "Stylesheet/Rewrite.rs"]
pub mod Rewrite;

#[path = "Stylesheet/Prefix.rs"]
pub mod Prefix;

#[path = "Stylesheet/Prefixer.rs"]
pub mod Prefixer;

/// Write the stylesheet bundle the workbench page links.
///
/// # Errors
///
/// Returns an error when a sheet cannot be read, the bundle cannot be written,
/// or a sheet cannot be parsed, visited or printed.
pub fn Fn(Paths:&Layout::RestLayoutRow) -> anyhow::Result<usize> {

	let Out = Join!(Paths.Target, Paths.Out);

	// A previous Rest stage wrote the bundle into `out`, where the browser
	// unit-test renderer's `**/*.css` preload would load it as a duplicate
	// product stylesheet. Remove that stale copy so additive rebuilds reach
	// the same tree as clean ones; the new bundle lives beside `out`.
	let Legacy = Legacy_BundlePath(&Out);

	let _ = std::fs::remove_file(&Legacy);

	let mut Sheets:Vec<std::path::PathBuf> = File::Fn(&Out, "css")
		.map(|Each| Each.path().to_path_buf())

		// The bundle now lives outside `out`; the legacy in-tree path is
		// filtered too in case a read-only or concurrently held file could
		// not be removed above.
		.filter(|Each| Each != &BundlePath(&Out) && Each != &Legacy)

		// Test fixtures are data, not product styles. Upstream can carry
		// non-UTF-8 fixtures (for example a UTF-16LE CSS file), which must
		// never enter the workbench stylesheet bundle.
		.filter(|Each| !Is_Test_Path(Each))
		.collect();

	// Path order, so the bundle is a function of the tree and not of the walk.
	Sheets.sort();

	let mut Bundle = Hosted::Text::Builder::TextBuilderRow::New();

	let Home = std::path::Path::new(&Out).join("vs/code/browser/workbench");

	for Each in &Sheets {
		let Text = Read!(Each);

		let Directory = Each.parent().unwrap_or(std::path::Path::new("."));

		let mut Comment = Hosted::Text::Builder::TextBuilderRow::New();

		let Label = Hosted::Path::Slash::Fn(&Each.to_string_lossy());

		Comment.Text("/* ").Text(&Label).Text(" */");

		Bundle.Line("");

		Bundle.Text(&Hosted::Line::End::Fn(&Comment.Finish()));

		Bundle.Text(&Rewrite(&Text, &Prefix(&Home, Directory))?);
	}

	Write!(BundlePath(&Out), Bundle.Finish());

	Ok(Sheets.len())
}

/// The retired in-tree bundle path
/// (`<Out>/vs/code/browser/workbench/workbench.css`).
fn Legacy_BundlePath(Out:&str) -> std::path::PathBuf {

	std::path::Path::new(Out).join("vs/code/browser/workbench/workbench.css")
}

/// Whether a stylesheet lives under an upstream `test` directory.
fn Is_Test_Path(Path:&std::path::Path) -> bool {

	Path.components().any(|Each| {
		match Each {
			std::path::Component::Normal(Name) => {
				Name.to_string_lossy().eq_ignore_ascii_case("test")
			},

			_ => false,
		}
	})
}

use Syntactic::TypeScript::Oxc::CSS::{
	stylesheet::{ParserOptions, PrinterOptions, StyleSheet},
	values::url::Url as CSSURL,
	visit_types,
	visitor::{Visit, VisitTypes, Visitor},
};

use crate::{
	Layout,
	Server::{
		File,
		Stylesheet::{
			BundlePath::Fn as BundlePath,
			Prefix::Fn as Prefix,
			Rewrite::Fn as Rewrite,
		},
	},
};

#[cfg(test)]
mod Tests {
	use super::{BundlePath, Is_Test_Path, Legacy_BundlePath};

	#[test]
	fn Excludes_Test_Stylesheets_From_The_Bundle() {
		assert!(Is_Test_Path(std::path::Path::new(
			"vs/platform/files/test/node/fixtures/service/some_utf16le.css"
		)));

		assert!(Is_Test_Path(std::path::Path::new(
			"vs\\workbench\\test\\browser\\style.css"
		)));

		assert!(!Is_Test_Path(std::path::Path::new(
			"vs/workbench/browser/media/contest.css"
		)));

		assert!(!Is_Test_Path(std::path::Path::new(
			"vs/workbench/contrib/terminal/browser/media/terminal.css"
		)));
	}

	#[test]
	fn Bundle_Lives_Beside_The_Compiled_Tree() {
		let Out = std::path::Path::new("Target").join("out");

		let Bundle = BundlePath(&Out.to_string_lossy());

		assert_eq!(
			Bundle,

			std::path::Path::new("Target").join("workbench.css")
		);

		assert!(
			!Bundle.starts_with(&Out),

			"the generated bundle must not be a `**/*.css` module under out"
		);

		assert_eq!(
			Legacy_BundlePath(&Out.to_string_lossy()),

			Out.join("vs/code/browser/workbench/workbench.css")
		);
	}
}
