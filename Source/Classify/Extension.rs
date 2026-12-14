//! # Classify::Extension: the extension a path names
//!
//! ## What this is
//!
//! The one place a file path's extension is read. `None` when the path has no
//! extension or it is not valid UTF-8.
//!
//! ## Why it exists
//!
//! The same predicate was written four times: `Classify::SourceType` read the
//! extension to pick a parser, and three walks in `Reach` and `Server` each
//! spelled `Entry.path().extension().map_or(true, |Each| Each != "js")` to skip
//! everything that is not a compiled module. One of them would eventually
//! disagree about a name the others accept.
//!
//! ## What it refuses
//!
//! - A guess: a path with no extension is `None`, never the empty string, so a
//!   caller cannot mistake "no extension" for "extension is empty".
//! - A case fold: extensions are read as written. Lowercasing here would make
//!   `FOO.JS` a module on this platform and not on another.

/// The extension the path names, without its dot.
pub fn Fn(Path:&std::path::Path) -> Option<&str> {
	Path.extension().and_then(|Each| Each.to_str())
}
