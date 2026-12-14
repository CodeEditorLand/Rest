//! # File::Write: write a text file, naming it when the write fails
//!
//! ## What this is
//!
//! `Write!(Path, Text)` is `std::fs::write` with the path in the error.
//!
//! ## Why it exists
//!
//! The same reason as `File::Read`: a write that fails inside a tree of eight
//! thousand files reported `io::Error` and nothing about where. A build that
//! cannot name the file it failed to write is a build that cannot be fixed from
//! its own log.
//!
//! ## What it refuses
//!
//! - A swallowed cause: the `io::Error` is kept.
//! - A partial write reported as success: the result is the `io::Result`, so a
//!   caller that ignores it still sees `()` and a caller that checks sees the
//!   error.
//! - A trait import: it builds its own error.

/// Write a text file, naming it in the error.
#[macro_export]
macro_rules! Write {
	($Path:expr, $Text:expr $(,)?) => {{
		// `AsRef` rather than `Path::new` so a caller can pass `&str`,
		// `String`, `&Path` or `PathBuf` without picking the right reference
		// depth.
		let Value = $Path;

		let Path:&::std::path::Path =
			::std::convert::AsRef::<::std::path::Path>::as_ref(&Value);

		::std::fs::write(Path, $Text).map_err(|Cause| {
			::anyhow::anyhow!("Cannot write {}: {}", Path.display(), Cause)
		})?
	}};
}
