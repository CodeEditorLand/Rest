//! # Read: read a text file, naming it when the read fails
//!
//! ## Contract
//!
//! - `Read!(<Path>) -> String`: reads the text file at `<Path>` and returns its
//!   contents, mapping an `io::Error` to an `anyhow::Error` that names the
//!   path.
//! - `MUST` bind `<Path>` once and name the same path in the error (mechanism:
//!   `let Value = $Path` and `AsRef::<Path>`).
//! - Refuses a swallowed cause: the `io::Error` is kept in the message
//!   (mechanism: `map_err`).
//! - Refuses a caller needing `anyhow::Context` in scope: it builds its own
//!   error with `::anyhow::anyhow!`.
//!
//! ## Limits
//!
//! - Expands to `?`, so the enclosing function must return a compatible
//!   `Result`.
//! - Does not create directories or normalise the path.
//!
//! Because: the `?` on `read_to_string` otherwise loses which of many paths
//! failed.

/// Read a text file, naming it in the error.
///
/// # Errors
///
/// Returns an `anyhow::Error` naming `<Path>` and the underlying `io::Error`
/// when the file cannot be read.
#[macro_export]
macro_rules! Read {

	($Path:expr $(,)?) => {{
		// `AsRef` rather than `Path::new` so a caller can pass `&str`,
		// `String`, `&Path` or `PathBuf` without picking the right reference
		// depth.
		let Value = $Path;

		let Path: &::std::path::Path =
			::std::convert::AsRef::<::std::path::Path>::as_ref(&Value);

		::std::fs::read_to_string(Path).map_err(|Cause| {
			::anyhow::anyhow!("Cannot read {}: {}", Path.display(), Cause)
		})?
	}};
}
