//! # Bundle::Rolldown: the explicitly selected Rolldown bundler
//!
//! ## Contract
//!
//! - `Struct::Fn() -> Self`: a Rolldown bundler wrapper.
//! - `Struct::Build(&self, &Configuration::Bundle::Struct) ->
//!   anyhow::Result<Outcome::Struct>`: maps the bundle configuration (entries,
//!   output directory, file pattern, format, platform, minification, tree
//!   shaking, source maps, externals, aliases, defines, banner, keep-names and
//!   chunk splitting) to `Bundler::Options`, runs Rolldown, and returns the
//!   bundled file list and output directory.
//! - Refuses a Rolldown build or write failure as `anyhow::Error` naming the
//!   entries (mechanism: `Result`).
//! - Refuses an unknown `Format` or `Platform` spelling as `anyhow::Error`
//!   (mechanism: `match` returning `Err`).
//!
//! ## Limits
//!
//! - `Watch` is not implemented through Rolldown's watcher here; a watch
//!   request runs one bundle. The vendored `rolldown` crate exposes only
//!   `Bundler::new`/`Bundler::write`; its watcher lives in the separate
//!   `rolldown_watcher`/`rolldown_fs_watcher` crates, which Rest does not
//!   depend on. Rest's `CLI::Run::Watch` owns live watching.
//! - `SplitChunks` maps to Rolldown's `code_splitting` gate: true keeps
//!   automatic shared chunks, false inlines dynamic imports into the entry.
//! - `Target` and `Declarations` are not mapped: `Bundler::Options` has no
//!   target field, and this pass emits no declaration files.

use std::path::{Path, PathBuf};

use rolldown::{OutputFormat, Platform, SourceMapType};

use crate::{Bundle::Outcome, Bundler, Configuration};

/// The Rolldown bundler wrapper.
pub struct Struct;

impl Struct {
	/// Create the bundler.
	pub fn Fn() -> Self { Self }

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

			"esmodule" | "esm" => OutputFormat::Esm,

			"iife" => OutputFormat::Iife,

			"umd" => OutputFormat::Umd,

			Other => {
				return Err(anyhow::anyhow!(
					"unknown bundle format `{Other}` (esm, cjs, iife, umd)"
				));
			},
		};

		let Platform = match Config.Platform.to_ascii_lowercase().as_str() {
			"node" => Platform::Node,

			"browser" => Platform::Browser,

			"neutral" => Platform::Neutral,

			Other => {
				return Err(anyhow::anyhow!(
					"unknown bundle platform `{Other}` (node, browser, \
					 neutral)"
				));
			},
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

		Bundler::Run(Bundler::Options {
			Cwd:std::env::current_dir().ok(),

			Entries:Config
				.Entries
				.iter()
				.map(|Each| PathBuf::from(Each))
				.collect(),

			OutDir:Some(PathBuf::from(&Config.OutputDir)),

			OutFile:None,

			Format:Some(Format),

			Platform:Some(Platform),

			Minify:Config.Minify,

			TreeShaking:Config.TreeShaking,

			External:Config.Externals.clone(),

			SourceMap,

			Alias:Config.Alias.clone(),

			EntryFileNames:Some(EntryFileNames.clone()),

			Define:Config.Define.clone(),

			Banner:Config.Banner.clone(),

			KeepNames:Config.KeepNames,

			CodeSplitting:Some(Config.SplitChunks),
		})
		.map_err(|Cause| anyhow::anyhow!(Cause))?;

		let mut Bundled = Vec::new();

		for Each in &Config.Entries {
			let Name = EntryFileNames.replace(
				"[name]",
				Path::new(Each)
					.file_stem()
					.and_then(|Each| Each.to_str())
					.unwrap_or("output"),
			);

			Bundled.push(format!("{}/{}", Config.OutputDir, Name));
		}

		Ok(Outcome::Struct {
			BundledFiles:Bundled.clone(),

			Hash:String::new(),

			OutputPath:Config.OutputDir.clone(),

			SourceMapPath:match (Config.SourceMap, Config.InlineSourceMap) {
				(true, false) => {
					Bundled.first().map(|Each| format!("{Each}.map"))
				},

				_ => None,
			},
		})
	}
}
