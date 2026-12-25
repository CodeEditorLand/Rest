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

		..BundlerOptions::default()
	})
	.map_err(|Each| format!("rolldown: {Each:?}"))?;

	futures::executor::block_on(Bundler.write())
		.map_err(|Each| format!("rolldown write: {Each:?}"))?;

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
