//! # Extension::Manifest::Roots: the source and output root of one entry
//!
//! ## Contract
//!
//! - `Fn(&Path, <Entry>) -> Option<(PathBuf, PathBuf)>`: maps an `out/...` or
//!   `<Prefix>/out/...` entry to its `src/` and `out/` roots; any other entry
//!   (such as a `dist/` bundle) answers `None`.
//!
//! ## Limits
//!
//! - `out/...` reads `src/`; `client/out/...` reads `client/src/`.

/// The source root and output root one `main`/`browser` entry compiles from
/// and to.
///
/// `out/...` reads `src/`; `client/out/...` reads `client/src/`. A `dist/`
/// entry is a bundle and has no per-file roots, so it answers `None`. The
/// compile pass and the catalogue gate both call this, so the two cannot
/// disagree about where an extension's source lives.
pub fn Fn(Directory: &Path, Entry: &str) -> Option<(PathBuf, PathBuf)> {
	let Relative = Spatial::Path::Module::Fn(Entry);

	let Prefix = match Relative.strip_prefix("out/") {
		Some(_) => String::new(),

		None => {
			match Relative.split_once("/out/") {
				Some((Prefix, _)) => Prefix.to_string(),

				None => return None,
			}
		},
	};

	let Base = match Prefix.is_empty() {
		true => Directory.to_path_buf(),

		false => Directory.join(&Prefix),
	};

	Some((Base.join("src"), Base.join("out")))
}

use std::path::{Path, PathBuf};
