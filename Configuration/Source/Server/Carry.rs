//! # Server::Carry: the asset half of the compile
//!
//! ## Contract
//!
//! - `Fn(From: &str, To: &str, Exclusions: &[&str]) -> anyhow::Result<usize>`:
//!   copies every file below `<From>` whose slash-normalised relative path
//!   contains no non-empty exclusion substring and that is not classified as
//!   TypeScript into `<To>`, creating parent directories, and returns the
//!   count.
//! - `MUST` skip every file `Classify::SourceType::Fn` classifies as TypeScript
//!   (`.ts`, `.tsx`, `.mts`), so source never lands in the compiled tree
//!   (mechanism: `is_typescript()` check).
//! - Refuses an I/O error from `create_dir_all` or `copy` as `Err` (mechanism:
//!   `?`/`anyhow::Result`).
//!
//! ## Limits
//!
//! - Exclusion matching is substring on the slash-normalised relative path, not
//!   a glob, so the same exclusions hold on every operating system.
//! - Unreadable walk entries and failed `strip_prefix` calls are skipped, not
//!   reported.
//! - Does not delete files already present under `<To>`.
//!
//! Because: the compile writes `.ts` output only, so assets must be copied
//! alongside it.

/// Copy every non-code file from the source tree into the output tree.
///
/// # Errors
///
/// Returns the `create_dir_all` or `copy` I/O error.
pub fn Fn(From:&str, To:&str, Exclusions:&[&str]) -> anyhow::Result<usize> {

	let mut Carried = 0usize;

	for Each in walkdir::WalkDir::new(From) {
		let Entry = R!(Take_Ok_Or(Each, Each, _, continue));

		if !Entry.file_type().is_file() {
			continue;
		}

		let Relative =
			R!(Take_Ok_Or(Entry.path().strip_prefix(From), Each, _, continue));

		let Text = Hosted::Path::Slash::Fn(&Relative.to_string_lossy());

		if Exclusions.iter().any(|Each| !Each.is_empty() && Text.contains(Each))

			|| crate::Classify::SourceType::Fn(&Text).is_typescript()

		{
			continue;
		}

		let Target = std::path::Path::new(To).join(Relative);

		match Target.parent() {
			Some(Parent) => {
				std::fs::create_dir_all(Parent)?;
			},

			None => {},
		}

		std::fs::copy(Entry.path(), &Target)?;

		Carried += 1;
	}

	Ok(Carried)
}
