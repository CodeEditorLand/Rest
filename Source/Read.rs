//! # File::Read: read a text file, naming it when the read fails
//!
//! ## What this is
//!
//! `Read!(Path)` is `std::fs::read_to_string` with the path in the error.
//!
//! ## Why it exists
//!
//! Every text read in the crate was `std::fs::read_to_string(Path)?`, and the
//! `?` threw away the one fact a failing build needs: which file. `anyhow`
//! carried the `io::Error` - "No such file or directory" - and the caller could
//! not say which of eight thousand paths produced it.
//!
//! A macro rather than a function because the argument is a path expression and
//! the result is used as an expression in the middle of a pipeline; a function
//! would add a call layer and a lifetime for no benefit, and the call site
//! would still spell the path twice.
//!
//! ## What it refuses
//!
//! - A swallowed cause: the `io::Error` is kept, not replaced.
//! - A path rebuilt for the message: the path is bound once, so the bytes read
//!   and the name reported cannot disagree.
//! - A trait import: it builds its own error, so a call site does not have to
//!   have `anyhow::Context` in scope to use it.

/// Read a text file, naming it in the error.
#[macro_export]
macro_rules! Read {
	($Path:expr $(,)?) => {{
		// `AsRef` rather than `Path::new` so a caller can pass `&str`,
		// `String`, `&Path` or `PathBuf` without picking the right reference
		// depth.
		let Value = $Path;

		let Path:&::std::path::Path =
			::std::convert::AsRef::<::std::path::Path>::as_ref(&Value);

		::std::fs::read_to_string(Path).map_err(|Cause| {
			::anyhow::anyhow!("Cannot read {}: {}", Path.display(), Cause)
		})?
	}};
}
