//! # Reducer::Scan: refresh the fact tables from the pinned source

/// `Rest/Scan`: refresh the fact tables from the pinned source.
///
/// # Errors
///
/// Returns the `Fact` dispatch error as a string prefixed with `Rest/Scan`.
pub fn Fn(_Store: &std::path::Path) -> Result<String, String> {
	R!((crate::CLI::Run::Inspect::Fact::Fn()
		.map(|_| String::from("derive Rest/Scan -> fact tables refreshed"))) |> Context("Rest/Scan failed"))
}
