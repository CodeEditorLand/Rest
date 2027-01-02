//! # Bundler::Run: run one Rolldown bundle
//!
//! ## Contract
//!
//! - `Fn(Options) -> Result<(), String>`: builds one `rolldown::Bundler`,
//!   resolves the bundle cache session (`Cache::Session`) from the request and
//!   Rolldown's normalized output layout, and either returns a verified hit,
//!   restores verified outputs through write-if-changed, or runs
//!   `Bundler::write` and records the emitted files with their verified
//!   dependency closure.
//! - `MUST` keep the miss path byte-identical to the uncached write: Rolldown
//!   writes the same files it wrote before, and the cache only records them.
//! - Refuses a Rolldown build or write error as `Err` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - The cache is skipped when `LAND_REACTOR_BUILD` disables the shared cache
//!   gate or when Rolldown would clean the output directory.

/// Run one Rolldown bundle.
pub fn Fn(Options: Options) -> Result<(), String> {
	let Resolve = match Options.Alias.is_empty() {
		true => None,

		false => {
			Some(ResolveOptions {
				alias: Some(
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

	let ExternalBare = Options.ExternalBare;

	let External = match External_List.is_empty() && !ExternalBare {
		true => None,

		false => {
			Some(IsExternal::Fn(Some(std::sync::Arc::new(
				move |Specifier: &str,

				      _Importer: Option<&str>,

				      _Resolved: bool| {
					let Patterns = External_List.clone();

					let Specifier = Specifier.to_string();

					Box::pin(async move {
						Ok((ExternalBare
							&& (!Specifier.starts_with('.')
								&& !Specifier.starts_with('/')
								&& !Specifier.starts_with('\\')
								&& !(Specifier.len() > 1
									&& Specifier.as_bytes()[1] == b':')))
							|| Patterns.iter().any(|Pattern| {
								Match_Pattern(Pattern, &Specifier)
							}))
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

	let Define: Option<BBTreeMap<String, String>> =
		match Options.Define.is_empty() {
			true => None,

			false => Some(Options.Define.iter().cloned().collect()),
		};

	// The configured target reaches OXC through Rolldown's transform options.
	// An empty target is the default (`esnext`); any other spelling is handed
	// to Rolldown, which refuses one it cannot resolve instead of silently
	// emitting the default.
	let Transform: Option<rolldown::BundlerTransformOptions> =
		match Options.Target.as_deref().map(str::trim) {
			Some(Target) if !Target.is_empty() => {
				Some(rolldown::BundlerTransformOptions {
					target: Some(rolldown::Either::Left(Target.to_string())),

					..Default::default()
				})
			},

			_ => None,
		};

	// The identity is computed from the request before `Bundler::new` consumes
	// the moved option fields; Rolldown's normalized output layout is mixed in
	// below once the bundler has resolved it.
	let Cache_Base = match Hosted::Cache::Enabled::Fn() {
		true => Cache::Base_Identity(&Options),

		false => None,
	};

	let mut Bundler = Bundler::new(BundlerOptions {
		input: Some(
			Options
				.Entries
				.iter()
				.enumerate()
				.map(|Each| {
					let (Index, Each) = Each;

					InputItem {
						name: Options.EntryNames.get(Index).cloned().flatten(),

						import: Each.to_string_lossy().to_string(),
					}
				})
				.collect(),
		),

		cwd: Options.CWD.clone(),

		external: External,

		platform: Options.Platform,

		transform: Transform,

		dir: Options
			.OutDir
			.as_ref()
			.map(|Each| Each.to_string_lossy().to_string()),

		file: Options
			.OutFile
			.as_ref()
			.map(|Each| Each.to_string_lossy().to_string()),

		format: Options.Format,

		entry_filenames: Options.EntryFileNames.map(Into::into),

		minify: match Options.Minify {
			true => Some(RawMinifyOptions::Bool(true)),

			false => None,
		},

		sourcemap: Options.SourceMap,

		resolve: Resolve,

		treeshake: TreeshakeOptions::Boolean(Options.TreeShaking),

		define: Define.map(|Each| Each.into_iter().collect()),

		module_types: match Options.ModuleTypes.is_empty() {
			true => None,

			false => Some(Options.ModuleTypes.into_iter().collect()),
		},

		banner: Options
			.Banner
			.map(|Each| rolldown::AddonOutputOption::String(Some(Each))),

		keep_names: match Options.KeepNames {
			true => Some(true),

			false => None,
		},

		code_splitting: match Options.CodeSplitting {
			Some(Value) => Some(CodeSplittingMode::Bool(Value)),

			// A single output file cannot hold the extra chunks dynamic
			// imports would split into, so Rolldown must inline them.
			None => {
				match Options.OutFile {
					Some(_) => Some(CodeSplittingMode::Bool(false)),

					None => None,
				}
			},
		},

		preserve_modules: match Options.PreserveModules {
			true => Some(true),

			false => None,
		},

		preserve_modules_root: Options.PreserveModulesRoot.clone(),

		..BundlerOptions::default()
	})
	.map_err(|Each| format!("rolldown: {Each:?}"))?;

	// Resolve the bundle cache session from Rolldown's effective output layout.
	// A clean-output build never skips its write path, and an unkeyable source
	// tree runs uncached.
	let (Cache_Session, Cache_CWD) = {
		let Normalized = Bundler.options();

		let CWD = Normalized.cwd.clone();

		let Out_Directory = Normalized.out_dir.clone();

		let File = Normalized.file.clone();

		let Session = if Normalized.clean_dir {
			None
		} else {
			Cache_Base.as_deref().and_then(|Base| {
				let Identity = Cache::Identity(
					Base,
					&CWD,
					&Out_Directory,
					File.as_deref(),
				);

				let Dist = {
					let Given = PathBuf::from(&Out_Directory);

					if Given.is_absolute() { Given } else { CWD.join(Given) }
				};

				Cache::Session::Of(&Identity, &CWD, &Dist)
			})
		};

		(Session, CWD)
	};

	if let Some(Session) = &Cache_Session {
		match Session.Begin() {
			Cache::Decision::Hit => {
				Cache::Report();

				return Ok(());
			},

			Cache::Decision::Restore(Files) => {
				let Outcome = Session
					.Restore(&Files)
					.map_err(|Each| format!("restore bundle: {Each}"));

				Cache::Report();

				return Outcome;
			},

			Cache::Decision::Rebuild(_Reason) => {},
		}
	}

	// Rolldown spawns its module-loader work onto the active Tokio runtime. A
	// synchronous caller with no runtime would otherwise drop those tasks
	// before they start, so drive the write on the process-wide shared
	// Hosted::Execution runtime (or the caller's runtime when one is current).
	let Written = match Hosted::Execution::Runtime::Available() {
		true => futures::executor::block_on(Bundler.write()),

		false => Hosted::Execution::Runtime::Block_On(Bundler.write()),
	};

	let Output = Written.map_err(|Each| format!("rolldown write: {Each:?}"))?;

	if let Some(Session) = &Cache_Session {
		let Dependencies = Cache::Dependencies(&Bundler, &Cache_CWD);

		let Files: Vec<(String, Vec<u8>)> = Output
			.assets
			.iter()
			.map(|Asset| {
				(
					Spatial::Path::Slash::Fn(Asset.filename()),
					Asset.content_as_bytes().to_vec(),
				)
			})
			.collect();

		Session.Finish(&Files, Dependencies);

		Cache::Report();
	}

	Ok(())
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;
use rolldown::{
	Bundler,
	BundlerOptions,
	CodeSplittingMode,
	InputItem,
	IsExternal,
	RawMinifyOptions,
	ResolveOptions,
	TreeshakeOptions,
};

use super::{
	Cache,
	Match_Pattern::Fn as Match_Pattern,
	Options::BundlerOptionsRow as Options,
};
