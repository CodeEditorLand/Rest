//! # Bundle::Rolldown::Build: bundle one configuration through Rolldown
//!
//! ## Contract
//!
//! - `Build(&self, &Configuration::Stage::Bundle::Struct) ->
//!   anyhow::Result<Outcome::BundleOutcomeRow>`: maps the bundle configuration
//!   (entries, output directory, file pattern, format, platform, minification,
//!   tree shaking, source maps, target, externals, aliases, defines, banner,
//!   keep-names and chunk splitting) to `Bundler::Options::Struct`, runs
//!   Rolldown, and returns the bundled file list and output directory.
//! - Refuses a Rolldown build or write failure as `anyhow::Error` naming the
//!   entries (mechanism: `Result`).
//! - Refuses an unknown `Format` or `Platform` spelling as `anyhow::Error`
//!   (mechanism: `match` returning `Err`).
//!
//! ## Limits
//!
//! - `Watch` is not implemented through Rolldown's watcher here; a watch
//!   request runs one bundle. The vendored `rolldown` crate declares only the
//!   `testing` and `experimental` features and exposes only
//!   `Bundler::new`/`Bundler::write`; its watcher lives in the separate
//!   `rolldown_watcher`/`rolldown_fs_watcher` crates, which Rest does not
//!   depend on. Rest's `CLI::Run::Build::Watch` owns live watching and falls
//!   back to the dependency-free polling helper
//!   `Compiler::Lifecycle::Watch::Poll` when the native watcher cannot be
//!   created.
//! - `SplitChunks` maps to Rolldown's `code_splitting` gate: true keeps
//!   automatic shared chunks, false inlines dynamic imports into the entry.
//! - `Target` is mapped into Rolldown's transform target, so the emitted
//!   JavaScript is lowered to the configured environment; Rolldown refuses an
//!   unknown target spelling.
//! - `Declarations` is not mapped: this pass emits no declaration files.

impl BundleRolldown {
	/// Bundle one configuration.
	pub fn Build(
		&self,

		Config: &Configuration::Stage::Bundle::StageBundleRow,
	) -> anyhow::Result<Outcome::BundleOutcomeRow> {
		if Config.Entries.is_empty() {
			return Ok(Outcome::BundleOutcomeRow {
				BundledFiles: Vec::new(),

				Hash: String::new(),

				OutputPath: Config.OutputDir.clone(),

				SourceMapPath: None,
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

		Bundler::Run::Fn(Bundler::Options::BundlerOptionsRow {
			CWD: std::env::current_dir().ok(),

			Entries: Config
				.Entries
				.iter()
				.map(|Each| PathBuf::from(Each))
				.collect(),

			EntryNames: Vec::new(),

			OutDir: Some(PathBuf::from(&Config.OutputDir)),

			OutFile: None,

			Format: Some(Format),

			Platform: Some(Platform),

			Target: Some(Config.Target.clone()),

			Minify: Config.Minify,

			TreeShaking: Config.TreeShaking,

			External: Config.Externals.clone(),

			ExternalBare: false,

			SourceMap,

			Alias: Config.Alias.clone(),

			EntryFileNames: Some(EntryFileNames.clone()),

			Define: Config.Define.clone(),

			ModuleTypes: Vec::new(),

			Banner: Config.Banner.clone(),

			KeepNames: Config.KeepNames,

			CodeSplitting: Some(Config.SplitChunks),

			PreserveModules: false,

			PreserveModulesRoot: None,
		})
		.map_err(|Cause| anyhow::anyhow!(Cause))?;

		let mut Bundled = Vec::new();

		for Each in &Config.Entries {
			Bundled.push(format!(
				"{}/{}",
				Config.OutputDir,
				EntryFileNames.replace(
					"[name]",
					Path::new(Each)
						.file_stem()
						.and_then(|Each| Each.to_str())
						.unwrap_or("output"),
				)
			));
		}

		Ok(Outcome::BundleOutcomeRow {
			BundledFiles: Bundled.clone(),

			Hash: String::new(),

			OutputPath: Config.OutputDir.clone(),

			SourceMapPath: match (Config.SourceMap, Config.InlineSourceMap) {
				(true, false) => {
					Bundled.first().map(|Each| format!("{Each}.map"))
				},

				_ => None,
			},
		})
	}
}

use std::path::{Path, PathBuf};

use rolldown::{OutputFormat, Platform, SourceMapType};

use crate::{Bundle::Outcome, Bundler, Configuration};
use super::BundleRolldown;
