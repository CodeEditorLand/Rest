//! # Bundler::Build: compile or bundle one entry

/// Compile or bundle one entry: bundle with Rolldown when `Bundle`, else
/// transpile the single file with OXC.
pub fn Fn(
	Land:&Path,

	Entry:&Path,

	Out:&Path,

	Bundle:bool,

	Wind:Option<&Path>,
) -> Result<(), String> {
	if !Bundle {
		let Source = std::fs::read_to_string(Entry)
			.map_err(|Each| format!("read {}: {Each}", Entry.display()))?;

		let Code =
			crate::Transpile::Fn(&Source, &Entry.to_string_lossy(), None)?;

		if let Some(Parent) = Out.parent() {
			std::fs::create_dir_all(Parent)
				.map_err(|Each| format!("mkdir {}: {Each}", Out.display()))?;
		}

		std::fs::write(Out, Code)
			.map_err(|Each| format!("write {}: {Each}", Out.display()))?;

		return Ok(());
	}

	let Wind = Wind.ok_or_else(|| {
		format!("rolldown bundle {}: no Wind root given", Entry.display())
	})?;

	let mut Options = Options::Fn(Entry.to_path_buf(), Out.to_path_buf());

	Options.Cwd = Some(Land.to_path_buf());

	Options.Alias = vec![(
		String::from("@codeeditorland/wind"),
		Wind.to_string_lossy().to_string(),
	)];

	Run(Options)
}

use std::path::Path;

use super::Options::Struct as Options;
use super::Run::Fn as Run;
