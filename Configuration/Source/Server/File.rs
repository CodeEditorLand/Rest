//! # Server::File: the files under `<tree>/vs` whose extension is asked for
//!
//! ## Contract
//!
//! - `Fn(Out: &str, Extension: &'static str) -> impl Iterator<Item =
//!   walkdir::DirEntry>`: walks `<Out>/vs` and yields every file whose
//!   extension equals `<Extension>`.
//! - `MUST` yield files only, never directory entries (mechanism:
//!   `file_type().is_file()` filter).
//! - Refuses a walk entry that fails to read: it is skipped (mechanism:
//!   `filter_map(|Each| Each.ok())`).
//!
//! ## Limits
//!
//! - Does not leave `<Out>/vs`; `extensions/` and generated bundles have their
//!   own owners.
//! - Uses `Classify::Extension::Fn` for the extension test.
//!
//! Because: three walks read this tree and the extension test must agree.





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
