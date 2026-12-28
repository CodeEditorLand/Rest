//! # Write: write a text file, naming it when the write fails
//!
//! ## Contract
//!
//! - `Write!(<Path>, <Text>) -> ()`: writes `<Text>` to `<Path>` and maps an
//!   `io::Error` to an `anyhow::Error` that names the path.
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
//! Because: the `?` on `write` otherwise loses which of many paths failed.

/// Write a text file, naming it in the error.
///
/// # Errors
///
/// Returns an `anyhow::Error` naming `<Path>` and the underlying `io::Error`
/// when the file cannot be written.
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
