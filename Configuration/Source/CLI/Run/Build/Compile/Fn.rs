//! # CLI::Run::Build::Compile::Fn: run the `Compile` verb
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> anyhow::Result<()>`: builds
//!   `Configuration::Request::Compile::Struct` from the arguments - `Input`,
//!   `Output`, `Parallel`, `Exclude`, and `Run::Options::Fn` - runs
//!   `Compiler::Lifecycle::Run::Fn`, then applies the store's fold rules to the
//!   output through `Apply::Defines::Fn` and prints the folded and refused
//!   counts. The implicit `__DEV__`, `__TRACK_DISPOSABLES__` and
//!   `__INCREMENT__` globals come from `Common::Build::Dev` and
//!   `Common::Build::Increment` unless the caller explicitly supplied them.
//! - Refuses a missing `--Input` or `--Output` at parse time (mechanism:
//!   required clap arguments) and a compiler error (mechanism:
//!   `anyhow::Result`); fold refusals are printed, not returned.
//!
//! ## Limits
//!
//! - The separator and suffix of `Entry` are not flags; the default carries
//!   both.
//! - Fold refusals do not change the returned `Ok`.

/// Run `Compile`: one build over the selected root.
pub async fn Fn(Compile:&BuildCompileRow) -> anyhow::Result<()> {

	Compiler::Lifecycle::Run::Fn::Fn(
		Configuration::Request::Compile::RequestCompileRow {
			Config:Options::Fn(
				&Compile.Target,

				&Compile.Module,

				Compile.SourceMaps,

				Compile.UseDefineForClassFields,

				Compile.JSX,

				Compile.Minify,

				Compile.Mangle,

				Compile.StripComments,

				Compile.Generated,
			),

			Entry:vec![vec![Compile.Input.clone()]],

			Exclude:Compile.Exclude.clone(),

			Output:Compile.Output.clone(),

			// The separator and the suffix are not flags: the default
			// carries both, so a caller cannot set them to a value the
			// walker would not match.
			..Configuration::Request::Compile::RequestCompileRow::default()
		},

		Compile.Parallel,
	)
	.await?;

	// The store's fold rules (`Freeze` rows for the active variant) apply to
	// the emitted JavaScript, the same pass `Server` runs on its tree.
	let Realised =
		crate::Apply::Defines::Fn(std::path::Path::new(&Compile.Output));

	for Each in &Realised.Refused {
		println!("refused	{}: {}", Each.Module, Each.Reason);
	}

	println!("folded	{} module(s)", Realised.Written.len());

	// Explicit `--Define KEY=VALUE` globals: applied after the store rules so
	// a build script can set the values esbuild used to carry (`__DEV__`,
	// `__INCREMENT__`, ...).
	let mut Raw = Compile.Define.clone();

	if let Some(File) = &Compile.DefineFile {
		let Text = Hosted::Scan::File::Text(std::path::Path::new(File))?;

		for Line in Text.lines() {
			let Line = Line.trim();

			if !Line.is_empty() {
				Raw.push(Line.to_string());
			}
		}
	}

	// The provider-owned globals: every Rest compile consumes the canonical
	// values of the shared define table unless the caller explicitly supplied
	// them (for example a test). This keeps Worker/Wind/Common output informed
	// without shell or Node helpers deciding the derivations.
	let Provider = Common::Build::Define::Environment::Fn();

	for (Define, Value) in Common::Build::Define::Resolve::Fn(&Provider) {
		let Prefix = format!("{Define}=");

		if !Raw.iter().any(|Each| Each.trim_start().starts_with(&Prefix)) {
			Raw.push(format!("{Define}={Value}"));
		}
	}

	let Extra = Defines::Fn(&Raw);

	if !Extra.is_empty() {
		let Folded = crate::Apply::Fold::Fn(
			std::path::Path::new(&Compile.Output),

			&Extra,
		);

		for Each in &Folded.Refused {
			println!("refused	{}: {}", Each.Module, Each.Reason);
		}

		println!("defined	{} module(s)", Folded.Written.len());
	}

	Ok(())
}

use crate::{Compiler, Configuration};

use super::{
	super::{super::Options, Compile::Defines},
	BuildCompileRow,
};
