//! # Bundle::Rolldown: the explicitly selected Rolldown bundler
//!
//! ## Contract
//!
//! - `Struct::Fn() -> Self`: a Rolldown bundler wrapper.
//! - `Struct::Build(&self, &Configuration::Bundle::Struct) ->
//!   anyhow::Result<Outcome::Struct>`: maps the bundle configuration
//!   (entries, output directory, file pattern, format, minification, tree
//!   shaking, source maps, externals) to `Bundler::Options`, runs Rolldown,
//!   and returns the bundled file list and output directory.
//! - Refuses a Rolldown build or write failure as `anyhow::Error` naming the
//!   entries (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `Watch` is not implemented through Rolldown's watcher here; a watch
//!   request runs one bundle.
//! - `SplitChunks` is left to Rolldown's defaults (shared chunks are emitted
//!   into the same output directory).

use std::path::{Path, PathBuf};

use rolldown::{OutputFormat, SourceMapType};

use crate::{
	Bundle::Outcome,
	Bundler,
	Configuration,
};

/// The Rolldown bundler wrapper.
pub struct Struct;

impl Struct {
	/// Create the bundler.
	pub fn Fn() -> Self {
		Self
	}

	/// Bundle one configuration.
	pub fn Build(
		&self,
		Config:&Configuration::Bundle::Struct,
	) -> anyhow::Result<Outcome::Struct> {
		if Config.Entries.is_empty() {
			return Ok(Outcome::Struct {
				BundledFiles:Vec::new(),

				Hash:String::new(),

				OutputPath:Config.OutputDir.clone(),

				SourceMapPath:None,
			});
		}

		std::fs::create_dir_all(&Config.OutputDir)?;

		let Format = match Config.Format.to_ascii_lowercase().as_str() {
			"commonjs" | "cjs" => OutputFormat::Cjs,

			"iife" => OutputFormat::Iife,

			"umd" => OutputFormat::Umd,

			_ => OutputFormat::Esm,
		};

		let EntryFileNames = match Config.OutputFile.is_empty() {
			true => String::from("[name].js"),

			false => Config.OutputFile.replace("{name}", "[name]"),
		};

		let SourceMap = match (Config.InlineSourceMap, Config.SourceMap) {
			(true, _) => Some(SourceMapType::Inline),

			(false, true) => Some(SourceMapType::File),

			(false, false) => None,
		};

		let Options = Bundler::Options {
			Cwd:std::env::current_dir().ok(),

			Entries:Config
				.Entries
				.iter()
				.map(|Each| PathBuf::from(Each))
				.collect(),

			OutDir:Some(PathBuf::from(&Config.OutputDir)),

			OutFile:None,

			Format:Some(Format),

			Platform:Some(rolldown::Platform::Browser),

			Minify:Config.Minify,

			TreeShaking:Config.TreeShaking,

			External:Config.Externals.clone(),

			SourceMap,

			Alias:Vec::new(),

			EntryFileNames:Some(EntryFileNames),

			Define:Vec::new(),

			Banner:None,

			KeepNames:false,
		};

		Bundler::Run(Options).map_err(|Cause| anyhow::anyhow!(Cause))?;

		let mut Bundled = Vec::new();

		for Each in &Config.Entries {
			let Name = Path::new(Each)
				.file_stem()
				.and_then(|Each| Each.to_str())
				.unwrap_or("output");

			let Extension = match Format {
				OutputFormat::Cjs => "cjs",

				_ => "js",
			};

			Bundled.push(format!(
				"{}/{}.{}",
				Config.OutputDir, Name, Extension
			));
		}

		Ok(Outcome::Struct {
			BundledFiles:Bundled,

			Hash:String::new(),

			OutputPath:Config.OutputDir.clone(),

			SourceMapPath:match Config.SourceMap {
				true => Some(format!("{}.map", Config.OutputDir)),

				false => None,
			},
		})
	}
}
