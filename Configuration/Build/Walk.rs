//! # Build::Walk: compile every TypeScript source under one directory

/// Compile every `.ts`/`.cts` under one directory, descending into
/// subdirectories.
pub(super) fn Fn(
	Directives: &mut Build,

	Root: &std::path::Path,

	Dir: &std::path::Path,

	Target: &std::path::Path,
) -> Result<(), Box<dyn std::error::Error>> {

	// Watch each walked directory as well as every compiled file: per-file
	// triggers alone cannot see a newly added `.ts`/`.cts` payload (or a
	// removed one), so the script would not rerun and its output would stay
	// stale.
	Directives.Watch_Existing(&Dir.display().to_string());

	for Each in std::fs::read_dir(Dir)? {
		let Each = Each?;

		let Path = Each.path();

		if Path.is_dir() {
			let Relative = Path.strip_prefix(Root)?;

			if Relative == std::path::Path::new("Inline")

				|| Relative == std::path::Path::new("Rewrite/Polyfill")

			{
				continue;
			}

			Fn(Directives, Root, &Path, Target)?;

			continue;
		}

		let Extension = Path.extension().and_then(|Each| Each.to_str());

		// `.ts` is a module program; `.cts` is a fragment placed inside a
		// method body, where a top-level `return` is valid in CommonJS but
		// rejected in an ECMAScript module.
		if Extension != Some("ts") && Extension != Some("cts") {
			continue;
		}

		let Out = Target.join(Path.strip_prefix(Root)?).with_extension("js");

		if let Some(Parent) = Out.parent() {
			std::fs::create_dir_all(Parent)?;
		}

		Compile::Fn(Directives, &Path, &Out, None)?;
	}

	Ok(())
}

use Compositional::Build::Build::BuildBuild as Build;

use super::Compile;
