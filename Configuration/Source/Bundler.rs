//! # Bundler: one Rolldown bundling call for Rest
//!
//! ## Contract
//!
//! - `Options`: one bundle request - entries, output file or directory, format,
//!   platform, minification, tree shaking, externals, source maps, aliases,
//!   entry file names, defines, banner, keep-names and code splitting.
//! - `Run(Options) -> Result<(), String>`: builds a `rolldown::Bundler` from
//!   the options and writes the bundle; refuses a Rolldown build or write error
//!   as `Err` (mechanism: `Result`).
//! - `Build(Land, Entry, Out, Bundle, Wind) -> Result<(), String>`: the live
//!   and tree-build entry point - `Bundle = true` bundles `Entry` into `Out` as
//!   an IIFE with `@codeeditorland/wind` aliased to `Wind`; `Bundle = false`
//!   transpiles the single file with OXC (`Transpile::Fn`).
//! - `MUST` resolve `@codeeditorland/wind` to the Wind root when bundling a
//!   shell polyfill (mechanism: `ResolveOptions.alias`).
//!
//! ## Limits
//!
//! - One call per build; no watch or incremental API is exposed here.
//! - `Run` blocks the calling thread while Rolldown writes (Rest's callers are
//!   synchronous tree/live phases).

use std::path::{Path, PathBuf};

use rolldown::{
	Bundler,
	BundlerOptions,
	CodeSplittingMode,
	InputItem,
	IsExternal,
	OutputFormat,
	Platform,
	RawMinifyOptions,
	ResolveOptions,
	SourceMapType,
	TreeshakeOptions,
};

/// One Rolldown bundle request.
pub struct Options {
	/// Working directory for resolution.
	pub Cwd:Option<PathBuf>,

	/// Entry files.
	pub Entries:Vec<PathBuf>,

	/// Output directory (multi-entry or when `OutFile` is absent).
	pub OutDir:Option<PathBuf>,

	/// Output file (single entry).
	pub OutFile:Option<PathBuf>,

	/// Output format; `None` keeps Rolldown's default (ESM).
	pub Format:Option<OutputFormat>,

	/// Target platform.
	pub Platform:Option<Platform>,

	/// Minify the output.
	pub Minify:bool,

	/// Tree shake unused code.
	pub TreeShaking:bool,

	/// Modules that are never bundled.
	pub External:Vec<String>,

	/// Source map mode.
	pub SourceMap:Option<SourceMapType>,

	/// `(specifier prefix, replacement)` aliases.
	pub Alias:Vec<(String, String)>,

	/// Entry file name template (for example `[name].js`).
	pub EntryFileNames:Option<String>,

	/// Compile-time defines (`name`, replacement expression text).
	pub Define:Vec<(String, String)>,

	/// Banner text prepended to the bundle.
	pub Banner:Option<String>,

	/// Keep function names when minifying.
	pub KeepNames:bool,

	/// Whether dynamic imports may become separate chunks; `None` keeps
	/// Rolldown's default (enabled).
	pub CodeSplitting:Option<bool>,
}

impl Options {
	/// Default options for one entry file.
	pub fn Fn(Entry:PathBuf, Out:PathBuf) -> Self {
		Self {
			Cwd:None,

			Entries:vec![Entry],

			OutDir:None,

			OutFile:Some(Out),

			Format:Some(OutputFormat::Iife),

			Platform:Some(Platform::Browser),

			Minify:false,

			TreeShaking:true,

			External:Vec::new(),

			SourceMap:None,

			Alias:Vec::new(),

			EntryFileNames:None,

			Define:Vec::new(),

			Banner:None,

			KeepNames:false,

			CodeSplitting:None,
		}
	}
}

/// Run one Rolldown bundle.
pub fn Run(Options:Options) -> Result<(), String> {
	let Resolve = match Options.Alias.is_empty() {
		true => None,

		false => {
			Some(ResolveOptions {
				alias:Some(
					Options
						.Alias
						.iter()
						.map(|(Key, Value)| {
							(Key.clone(), vec![Some(Value.clone())])
						})
						.collect(),
				),

				..ResolveOptions::default()
			})
		},
	};

	let External_List = Options.External.clone();

	let External = match External_List.is_empty() {
		true => None,

		false => {
			Some(IsExternal::Fn(Some(std::sync::Arc::new(
				move |Specifier:&str,

				      _Importer:Option<&str>,

				      _Resolved:bool| {
					let Patterns = External_List.clone();

					let Specifier = Specifier.to_string();

					Box::pin(async move {
						Ok(Patterns
							.iter()
							.any(|Pattern| Match_Pattern(Pattern, &Specifier)))
					})
						as std::pin::Pin<
							Box<
								dyn std::future::Future<
										Output = anyhow::Result<bool>,
									> + Send
									+ 'static,
							>,
						>
				},
			))))
		},
	};

	let Define:Option<std::collections::HashMap<String, String>> =
		match Options.Define.is_empty() {
			true => None,

			false => Some(Options.Define.iter().cloned().collect()),
		};

	let mut Bundler = Bundler::new(BundlerOptions {
		input:Some(
			Options
				.Entries
				.iter()
				.map(|Each| {
					InputItem {
						name:None,

						import:Each.to_string_lossy().to_string(),
					}
				})
				.collect(),
		),

		cwd:Options.Cwd.clone(),

		external:External,

		platform:Options.Platform,

		dir:Options
			.OutDir
			.as_ref()
			.map(|Each| Each.to_string_lossy().to_string()),

		file:Options
			.OutFile
			.as_ref()
			.map(|Each| Each.to_string_lossy().to_string()),

		format:Options.Format,

		entry_filenames:Options.EntryFileNames.map(Into::into),

		minify:match Options.Minify {
			true => Some(RawMinifyOptions::Bool(true)),

			false => None,
		},

		sourcemap:Options.SourceMap,

		resolve:Resolve,

		treeshake:TreeshakeOptions::Boolean(Options.TreeShaking),

		define:Define.map(|Each| Each.into_iter().collect()),

		banner:Options
			.Banner
			.map(|Each| rolldown::AddonOutputOption::String(Some(Each))),

		keep_names:match Options.KeepNames {
			true => Some(true),

			false => None,
		},

		code_splitting:Options.CodeSplitting.map(CodeSplittingMode::Bool),

		..BundlerOptions::default()
	})
	.map_err(|Each| format!("rolldown: {Each:?}"))?;

	futures::executor::block_on(Bundler.write())
		.map_err(|Each| format!("rolldown write: {Each:?}"))?;

	Ok(())
}

/// Match an external pattern against a module specifier: `*` matches any run
/// of characters anywhere in the pattern; a pattern without `*` matches the
/// specifier itself and its package subpaths (`vscode` matches `vscode/foo`).
fn Match_Pattern(Pattern:&str, Specifier:&str) -> bool {
	if Pattern.contains('*') {
		let Pattern:Vec<char> = Pattern.chars().collect();

		let Specifier:Vec<char> = Specifier.chars().collect();

		let (mut P, mut S) = (0usize, 0usize);

		let (mut Star, mut Mark) = (None::<usize>, 0usize);

		while S < Specifier.len() {
			match P < Pattern.len()
				&& (Pattern[P] == '?' || Pattern[P] == Specifier[S])
			{
				true => {
					P += 1;

					S += 1;
				},

				false => {
					match P < Pattern.len() && Pattern[P] == '*' {
						true => {
							Star = Some(P);

							Mark = S;

							P += 1;
						},

						false => {
							match Star {
								Some(At) => {
									P = At + 1;

									Mark += 1;

									S = Mark;
								},

								None => return false,
							}
						},
					}
				},
			}
		}

		while P < Pattern.len() && Pattern[P] == '*' {
			P += 1;
		}

		P == Pattern.len()
	} else {
		Specifier == Pattern
			|| Specifier
				.strip_prefix(Pattern)
				.map(|Rest| Rest.starts_with('/'))
				.unwrap_or(false)
	}
}

/// Compile or bundle one entry: bundle with Rolldown when `Bundle`, else
/// transpile the single file with OXC.
pub fn Build(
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
