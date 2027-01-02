//! # Write: write a text file, naming it when the write fails
//!
//! ## Contract
//!
//! - `Write!(<Path>, <Text>) -> ()`: writes `<Text>` to `<Path>` through the
//!   shared `Hosted::File::Writes::WriteChanged` owner (atomic replace, missing parents
//!   created, identical bytes skipped) and maps a failure to an `anyhow::Error`
//!   that names the path.
//! - `MUST` bind `<Path>` and `<Text>` once and name the same path in the error
//!   (mechanism: `let Value = $Path`/`let Text_Value = $Text` and `AsRef`).
//! - Refuses a swallowed cause: the owner's failure text is kept in the message
//!   (mechanism: `map_err`).
//! - Refuses a caller needing `anyhow::Context` in scope: it builds its own
//!   error with `::anyhow::anyhow!`.
//!
//! ## Limits
//!
//! - Expands to `?`, so the enclosing function must return a compatible
//!   `Result`.
//! - Does not normalise the path; parent-directory creation and atomic
//!   replacement belong to `Hosted::File::Writes::WriteChanged`.
//!
//! Because: the `?` on a raw write otherwise loses which of many paths failed
//! and leaves a torn file behind.

/// Write a text file atomically, naming it in the error.
///
/// # Errors
///
/// Returns an `anyhow::Error` naming `<Path>` and the underlying owner failure
/// when the file cannot be written.
#[macro_export]
macro_rules! Write {
	($Path:expr, $Text:expr $(,)?) => {{
		// `AsRef` rather than `Path::new` so a caller can pass `&str`,
		// `String`, `&Path` or `PathBuf` without picking the right reference
		// depth.
		let Value = $Path;

		let Path: &::std::path::Path =
			::std::convert::AsRef::<::std::path::Path>::as_ref(&Value);

		let Text_Value = $Text;

		let Text: &str = ::std::convert::AsRef::<str>::as_ref(&Text_Value);

		::Hosted::File::Writes::WriteChanged::Fn(Path, Text).map_err(|Cause| {
			::anyhow::anyhow!("Cannot write {}: {}", Path.display(), Cause)
		})?;

		let _ = ::Hosted::Scan::Cache::Invalidate_Any(Path);
	}};
}
