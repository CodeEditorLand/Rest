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
//! - Records one `Rest.Asset.Carry` `Hosted::Stage` row around the copy batch
//!   with wall, CPU and peak working set for the Asset workload; telemetry is
//!   best-effort observation and never changes the returned count or error.
//!
//! Because: the compile writes `.ts` output only, so assets must be copied
//! alongside it.

/// Copy every non-code file from the source tree into the output tree.
///
/// # Errors
///
/// Returns the `create_dir_all` or `copy` I/O error.
pub fn Fn(From: &str, To: &str, Exclusions: &[&str]) -> anyhow::Result<usize> {
	let (Outcome, Measured) =
		Hosted::Stage::Measure(|| Fn_Inner(From, To, Exclusions));

	let Detail = match &Outcome {
		Ok(Carried) => {
			Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Always_Run,
			)
			.With_Changed(*Carried > 0)
		},

		Err(_) => {
			Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Always_Run,
			)
			.With_Success(false)
		},
	};

	let _ = Hosted::Stage::Emit(Hosted::Stage::Record::From(
		"Rest.Asset.Carry",
		"Element/Rest/Configuration/Source/Server/Carry.rs",
		Measured,
		Detail,
	));

	Outcome
}

fn Fn_Inner(
	From: &str,

	To: &str,

	Exclusions: &[&str],
) -> anyhow::Result<usize> {
	let mut Carried = 0usize;

	for Each in walkdir::WalkDir::new(From) {
		let Entry = R!(Take_Ok_Or(Each, Each, _, continue));

		if !Entry.file_type().is_file() {
			continue;
		}

		let Relative =
			R!(Take_Ok_Or(Entry.path().strip_prefix(From), Each, _, continue));

		let Text = Spatial::Path::Slash::Fn(&Relative.to_string_lossy());

		if Exclusions
			.iter()
			.any(|Each| !Each.is_empty() && Text.contains(*Each))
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

		Hosted::File::Writes::CopyChanged::Fn(Entry.path(), &Target).map_err(
			|Why| {
				anyhow::anyhow!(
					"copy {} to {}: {Why}",
					Entry.path().display(),
					Target.display()
				)
			},
		)?;

		Carried += 1;
	}

	Ok(Carried)
}
