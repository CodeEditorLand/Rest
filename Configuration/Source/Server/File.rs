//! # Server::Files: the files under `<tree>/vs` whose extension is asked for
//!
//! ## What this is
//!
//! One walk over the compiled tree's `vs/` directory, filtered to a single
//! extension.
//!
//! ## Why it exists
//!
//! Three walks read this tree - the dependency scan, the CSS-import strip and
//! the stylesheet bundle - and each carried its own copy of the walk, the
//! error skip and the extension test. The extension test is the one that can
//! disagree: two of the three spelled `!= Some("js")` and the third
//! `== Some("css")`, which is the same predicate with the answer inverted, and
//! a fourth walk written from scratch would have had a fourth chance to get
//! it wrong.
//!
//! ## What it refuses
//!
//! - A walk that leaves `vs/`: the product's modules live there; `extensions/`
//!   and the generated bundles have their own owners.
//! - A directory entry: only files are yielded.

/// The files under `<tree>/vs` whose extension is `Extension`.
pub fn Fn(
	Out:&str,

	Extension:&'static str,
) -> impl Iterator<Item = walkdir::DirEntry> {
	walkdir::WalkDir::new(Join!(Out, "vs"))
		.into_iter()
		.filter_map(|Each| Each.ok())
		.filter(move |Each| {
			Each.file_type().is_file()
				&& crate::Classify::Extension::Fn(Each.path())
					== Some(Extension)
		})
}
