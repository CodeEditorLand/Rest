//! # CLI::Run::Walk: run the walk with one set of options
//!
//! ## Contract
//!
//! - `Fn(Root, Pattern, Exclude, Parallel, Output) -> anyhow::Result<()>`:
//!   builds `CLI::Path::Options::PathOptionsRow` and
//!   `CLI::Path::Entry::PathEntryRow`, then runs `CLI::Path::Parallel::Fn::Fn`
//!   or `CLI::Path::Sequential::Fn`.
//!
//! ## Limits
//!
//! - A parallel builder failure is returned as an `anyhow::Error`; a sequential
//!   result is not returned as an error.
//! - It is private to the `Run` module tree.

/// Run the walk with one set of options.
pub(super) async fn Fn(
	Root: &str,

	Pattern: &str,

	Exclude: &[String],

	Parallel: bool,

	Output: &str,
) -> anyhow::Result<()> {
	let Options = crate::CLI::Path::Options::PathOptionsRow::Fn(
		Root, Pattern, Exclude, Parallel, Output,
	);

	let Entry = crate::CLI::Path::Entry::PathEntryRow::Fn(&Options);

	match Entry.Parallel {
		true => {
			crate::CLI::Path::Parallel::Fn::Fn(Entry)
				.await
				.map_err(anyhow::Error::msg)?;
		},

		false => {
			crate::CLI::Path::Sequential::Fn(Entry).await;
		},
	}

	Ok(())
}
