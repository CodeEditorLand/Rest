//! # Worker::Detect::Describe: the facts one worker file carries

/// The facts one worker file carries.
pub(crate) fn Fn(
	Path: &Path,

	Config: &Configuration::Stage::Worker::StageWorker,
) -> Info::WorkerInfo {
	let Name = R!(Path |> Name |> Or(""));

	let Shared = Name.contains("SharedWorker") || Name.contains("shared");

	let Kind = match Shared {
		true => crate::Worker::Kind::WorkerKindEnum::Classic,

		false => Config.Kind,
	};

	let mut Info = Info::WorkerInfo::Fn(Path.to_string_lossy().as_ref(), Kind);

	Info.Name = Info.Name.replace(".worker", "").replace("-worker", "");

	Info.Shared = Shared;

	Info.OutputPath = R!(Path::new(&Config.OutputDir)
		.join(format!("{}.js", Info.Name))
		|> Lossy);

	Info.Dependencies = Imports(Path);

	Info
}

use std::path::{Path, PathBuf};

use rayon::prelude::*;
use walkdir::WalkDir;

use crate::{
	Configuration,
	Worker::{Detect::Imports::Fn as Imports, Info},
};
