//! # Bundler::Run: run one Rolldown bundle

/// Run one Rolldown bundle.
pub fn Fn(Options:Options) -> Result<(), String> {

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

	let ExternalBare = Options.ExternalBare;

	let External = match External_List.is_empty() && !ExternalBare {
		true => None,

		false => {
			Some(IsExternal::Fn(Some(std::sync::Arc::new(
				move |Specifier:&str,

				      _Importer:Option<&str>,

				      _Resolved:bool| {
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

	let Define:Option<std::collections::HashMap<String, String>> =
		match Options.Define.is_empty() {
			true => None,

			false => Some(Options.Define.iter().cloned().collect()),
		};

	// The configured target reaches OXC through Rolldown's transform options.
	// An empty target is the default (`esnext`); any other spelling is handed
	// to Rolldown, which refuses one it cannot resolve instead of silently
	// emitting the default.
	let Transform:Option<rolldown::BundlerTransformOptions> =
		match Options.Target.as_deref().map(str::trim) {
			Some(Target) if !Target.is_empty() => {
				Some(rolldown::BundlerTransformOptions {
					target:Some(rolldown::Either::Left(Target.to_string())),

					..Default::default()
				})
			},

			_ => None,
		};

	let mut Bundler = Bundler::new(BundlerOptions {
		input:Some(
			Options
				.Entries
				.iter()
				.enumerate()
				.map(|Each| {
					let (Index, Each) = Each;

					InputItem {
						name:Options.EntryNames.get(Index).cloned().flatten(),

						import:Each.to_string_lossy().to_string(),
					}
				})
				.collect(),
		),

		cwd:Options.CWD.clone(),

		external:External,

		platform:Options.Platform,

		transform:Transform,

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

		module_types:match Options.ModuleTypes.is_empty() {
			true => None,

			false => Some(Options.ModuleTypes.into_iter().collect()),
		},

		banner:Options
			.Banner
			.map(|Each| rolldown::AddonOutputOption::String(Some(Each))),

		keep_names:match Options.KeepNames {
			true => Some(true),

			false => None,
		},

		code_splitting:match Options.CodeSplitting {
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

		preserve_modules:match Options.PreserveModules {
			true => Some(true),

			false => None,
		},

		preserve_modules_root:Options.PreserveModulesRoot.clone(),

		..BundlerOptions::default()
	})
	.map_err(|Each| format!("rolldown: {Each:?}"))?;

	// Rolldown spawns its module-loader work onto the active Tokio runtime. A
	// synchronous caller with no runtime would otherwise drop those tasks
	// before they start, so host the write on a small temporary runtime.
	let Written = match tokio::runtime::Handle::try_current() {
		Ok(_) => futures::executor::block_on(Bundler.write()),

		Err(_) => {
			let Runtime = R!((tokio::runtime::Builder::new_multi_thread()
				.worker_threads(2)
				.enable_all()
				.build()) |> Context("rolldown runtime"))?;

			Runtime.block_on(Bundler.write())
		},
	};

	Written.map_err(|Each| format!("rolldown write: {Each:?}"))?;

	Ok(())
}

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

use super::{Match_Pattern::Fn as Match_Pattern, Options::Struct as Options};
