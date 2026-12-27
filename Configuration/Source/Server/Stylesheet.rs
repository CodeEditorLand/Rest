//! # Server::Stylesheet: the one stylesheet bundle the workbench page links
//!
//! ## Contract
//!
//! - `BundlePath(<Out>) -> PathBuf`: the bundle's own path,
//!   `<Out>/vs/code/browser/workbench/workbench.css`.
//! - `Fn(&Layout::Struct) -> anyhow::Result<usize>`: collects every `.css` file
//!   under `<Target>/<Out>/vs` through `Server::File::Fn`, excludes the bundle
//!   itself and test-directory fixtures (upstream tests may carry binary or
//!   non-product CSS), sorts by path, concatenates each sheet under a `/*
//!   <path> */` comment (the path slash-normalised), and rewrites every
//!   relative `url(...)` so it resolves from the bundle's directory; returns
//!   the number of sheets.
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
		// Test fixtures are data, not product styles. Upstream can carry
		// non-UTF-8 fixtures (for example a UTF-16LE CSS file), which must
		// never enter the workbench stylesheet bundle.
		.filter(|Each| !Is_Test_Path(Each))
		.collect();

	// Path order, so the bundle is a function of the tree and not of the walk.
	Sheets.sort();

	let mut Bundle = Hosted::Text::Builder::Struct::New();

	let Home = std::path::Path::new(&Out).join("vs/code/browser/workbench");

	for Each in &Sheets {
		let Text = Read!(Each);

		let Directory = Each.parent().unwrap_or(std::path::Path::new("."));

		let mut Comment = Hosted::Text::Builder::Struct::New();

		let Label = Hosted::Path::Slash::Fn(&Each.to_string_lossy());

		Comment.Text("/* ").Text(&Label).Text(" */");

		Bundle.Line("");

		Bundle.Text(&Hosted::Line::End::Fn(&Comment.Finish()));

		Bundle.Text(&Rewrite(&Text, &Prefix(&Home, Directory))?);
	}

	Write!(BundlePath(&Out), Bundle.Finish());

	Ok(Sheets.len())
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
	use super::Is_Test_Path;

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
}
