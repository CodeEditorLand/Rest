//! # CLI::Run::Build::Bundle::Fn: bundle one entry with Rolldown
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> anyhow::Result<()>`: maps the request to
//!   `Bundler::Options::PathOptionsRow` and runs Rolldown; refuses an unknown
//!   format or platform, a malformed define, or a Rolldown failure (mechanism:
//!   `anyhow::Result`).
//!
//! ## Limits
//!
//! - One entry per invocation; `Bundle::Rolldown` owns multi-entry bundles.
//! - A define value is passed through as written (shell quotes JSON strings).

/// Run one bundle.
pub fn Fn(Options: &BuildBundle) -> anyhow::Result<()> {
	let Format = match Options.Format.to_ascii_lowercase().as_str() {
		"esm" | "esmodule" => OutputFormat::Esm,

		"cjs" | "commonjs" => OutputFormat::Cjs,

		"iife" => OutputFormat::Iife,

		"umd" => OutputFormat::Umd,

		Other => {
			return Err(anyhow::anyhow!(
				"unknown bundle format `{Other}` (esm, cjs, iife, umd)"
			));
		},
	};

	let Platform = match Options.Platform.to_ascii_lowercase().as_str() {
		"node" => Platform::Node,

		"browser" => Platform::Browser,

		"neutral" => Platform::Neutral,

		Other => {
			return Err(anyhow::anyhow!(
				"unknown bundle platform `{Other}` (node, browser, neutral)"
			));
		},
	};

	let mut Define = Vec::new();

	let mut Raw: Vec<String> = Options.Define.clone();

	if let Some(File) = &Options.DefineFile {
		let Text = Hosted::Scan::File::Text(std::path::Path::new(File))
			.map_err(|Each| {
				anyhow::anyhow!("read define file {File}: {Each}")
			})?;

		for Line in Text.lines() {
			let Line = Line.trim();

			if !Line.is_empty() {
				Raw.push(Line.to_string());
			}
		}
	}

	for Each in &Raw {
		let Some((Key, Value)) = Each.split_once('=') else {
			return Err(anyhow::anyhow!("define `{Each}` is not KEY=VALUE"));
		};

		Define.push((Key.to_string(), Value.to_string()));
	}

	let mut Alias = Vec::new();

	for Each in &Options.Alias {
		let Some((Key, Value)) = Each.split_once('=') else {
			return Err(anyhow::anyhow!(
				"alias `{Each}` is not specifier=replacement"
			));
		};

		Alias.push((Key.to_string(), Value.to_string()));
	}

	Bundler::Run::Fn(Bundler::Options::BundlerOptionsRow {
		CWD: std::env::current_dir().ok(),

		Entries: vec![std::path::PathBuf::from(&Options.Entry)],

		EntryNames: Vec::new(),

		OutDir: None,

		OutFile: Some(std::path::PathBuf::from(&Options.Out)),

		Format: Some(Format),

		Platform: Some(Platform),

		Target: Some(Options.Target.clone()),

		Minify: Options.Minify,

		TreeShaking: true,

		External: Options.External.clone(),

		ExternalBare: false,

		SourceMap: match Options.SourceMaps {
			true => Some(SourceMapType::File),

			false => None,
		},

		Alias,

		EntryFileNames: None,

		Define,

		ModuleTypes: Vec::new(),

		Banner: Options.Banner.clone(),

		KeepNames: Options.KeepNames,

		CodeSplitting: None,

		PreserveModules: false,

		PreserveModulesRoot: None,
	})
	.map_err(anyhow::Error::msg)
}

#[cfg(test)]
mod Tests {
	use super::Fn;
	use crate::CLI::Run::Build::Bundle::BuildBundle;

	fn Request(Format: &str, Platform: &str) -> BuildBundle {
		BuildBundle {
			Entry: String::from("entry.js"),
			Out: String::from("out.js"),
			Format: Format.to_string(),
			Platform: Platform.to_string(),
			Target: String::from("esnext"),
			Minify: false,
			SourceMaps: false,
			External: Vec::new(),
			Define: Vec::new(),
			DefineFile: None,
			Alias: Vec::new(),
			Banner: None,
			KeepNames: false,
		}
	}

	#[test]
	fn UnknownFormatAndPlatformKeepOwnerErrorsBeforeBundling() {
		let Format_Error = Fn(&Request("system", "node")).expect_err("unknown format");

		assert!(
			Format_Error
				.to_string()
				.contains("unknown bundle format `system` (esm, cjs, iife, umd)"),
			"{Format_Error}"
		);

		let Platform_Error = Fn(&Request("esm", "deno")).expect_err("unknown platform");

		assert!(
			Platform_Error
				.to_string()
				.contains("unknown bundle platform `deno` (node, browser, neutral)"),
			"{Platform_Error}"
		);
	}
}

use rolldown::{OutputFormat, Platform, SourceMapType};

use crate::Bundler;
use super::BuildBundle;
