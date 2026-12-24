//! # Worker::Detect::Describe

use std::path::Path;
use std::path::PathBuf;

use rayon::prelude::*;
use walkdir::WalkDir;

use crate::Configuration;
use crate::Worker::Info;
use crate::Worker::Detect::Imports::Fn as Imports;


/// The facts one worker file carries.
pub(crate) fn Fn(Path:&Path, Config:&Configuration::Stage::Worker::Struct) -> Info::Struct {
	let Name = R!(Path |> Name |> Or(""));

	let Shared = Name.contains("SharedWorker") || Name.contains("shared");

	let Kind = match Shared {
		true => crate::Worker::Kind::Enum::Classic,

		false => Config.Kind,
	};

	let mut Info = Info::Struct::Fn(Path.to_string_lossy().as_ref(), Kind);

	Info.Name = Info.Name.replace(".worker", "").replace("-worker", "");

	Info.Shared = Shared;

	Info.OutputPath = R!(Path::new(&Config.OutputDir)
		.join(format!("{}.js", Info.Name))
		|> Lossy);

	Info.Dependencies = Imports(Path);

	Info
}
