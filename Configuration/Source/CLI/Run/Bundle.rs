//! # CLI::Run::Bundle: bundle one entry with Rolldown
//!
//! ## Contract
//!
//! - `Struct`: the bundle request - entry, output file, format, platform,
//!   minify, source maps, externals, defines and define file, aliases, banner
//!   and keep-names.
//! - `Fn(&Struct) -> anyhow::Result<()>`: maps the request to
//!   `Bundler::Options` and runs Rolldown; refuses an unknown format or
//!   platform, a malformed define, or a Rolldown failure (mechanism:
//!   `anyhow::Result`).
//!
//! ## Limits
//!
//! - One entry per invocation; `Bundle::Rolldown` owns multi-entry bundles.
//! - A define value is passed through as written (shell quotes JSON strings).

use rolldown::{OutputFormat, Platform, SourceMapType};

use crate::Bundler;

/// One `Rest Bundle` request.
pub struct Struct {
	/// Entry module to bundle.
	pub Entry:String,

	/// Output file.
	pub Out:String,

	/// Output format (`esm`, `cjs`, `iife`, `umd`).
	pub Format:String,

	/// Target platform (`node`, `browser`, `neutral`).
	pub Platform:String,

	/// Minify the output.
	pub Minify:bool,

	/// Emit a source map.
	pub SourceMaps:bool,

	/// Modules never bundled.
	pub External:Vec<String>,

	/// `KEY=VALUE` compile-time defines.
	pub Define:Vec<String>,

	/// File of `KEY=VALUE` defines, one per line.
	pub DefineFile:Option<String>,

	/// `specifier=replacement` aliases.
	pub Alias:Vec<String>,

	/// Banner text prepended to the bundle.
	pub Banner:Option<String>,

	/// Keep function names when minifying.
	pub KeepNames:bool,
}

/// Run one bundle.
pub fn Fn(Options:&Struct) -> anyhow::Result<()> {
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

	let mut Raw:Vec<String> = Options.Define.clone();

	if let Some(File) = &Options.DefineFile {
		let Text = std::fs::read_to_string(File).map_err(|Each| {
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

	Bundler::Run(Bundler::Options {
		Cwd:std::env::current_dir().ok(),

		Entries:vec![std::path::PathBuf::from(&Options.Entry)],

		OutDir:None,

		OutFile:Some(std::path::PathBuf::from(&Options.Out)),

		Format:Some(Format),

		Platform:Some(Platform),

		Minify:Options.Minify,

		TreeShaking:true,

		External:Options.External.clone(),

		SourceMap:match Options.SourceMaps {
			true => Some(SourceMapType::File),

			false => None,
		},

		Alias,

		EntryFileNames:None,

		Define,

		Banner:Options.Banner.clone(),

		KeepNames:Options.KeepNames,

		CodeSplitting:None,
	})
	.map_err(anyhow::Error::msg)
}
