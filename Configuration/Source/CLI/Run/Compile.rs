//! # CLI::Run::Compile: the `Compile` verb
//!
//! ## Contract
//!
//! - `Struct`: the parsed arguments of one `Compile` run: `Input`, `Output`,
//!   `Target`, `Module`, `SourceMaps`, `UseDefineForClassFields`, `Parallel`
//!   and `Exclude`.
//! - `Fn(&Struct) -> anyhow::Result<()>`: builds
//!   `Configuration::Compile::Struct` from the arguments - `Input`, `Output`,
//!   `Parallel`, `Exclude`, and `Run::Options::Fn` - runs `Compiler::Run::Fn`,
//!   then applies the store's fold rules to the output through `Apply::Defines`
//!   and prints the folded and refused counts. The implicit `__DEV__`,
//!   `__TRACK_DISPOSABLES__` and `__INCREMENT__` globals come from
//!   `Common::Build::Dev` and `Common::Build::Increment` unless the caller
//!   explicitly supplied them.
//! - Refuses a missing `--Input` or `--Output` at parse time (mechanism:
//!   required clap arguments) and a compiler error (mechanism:
//!   `anyhow::Result`); fold refusals are printed, not returned.
//!
//! ## Limits
//!
//! - The separator and suffix of `Entry` are not flags; the default carries
//!   both.
//! - Fold refusals do not change the returned `Ok`.

use crate::{Compiler, Configuration};

use super::Options;

/// The arguments of one `Compile` run.
pub struct Struct {

	/// Input directory containing TypeScript files.
	pub Input:String,

	/// Output directory for compiled JavaScript files.
	pub Output:String,

	/// ECMAScript target.
	pub Target:String,

	/// Module system.
	pub Module:String,

	/// Whether to emit source maps.
	pub SourceMaps:bool,

	/// Whether to use `defineForClassFields`.
	pub UseDefineForClassFields:bool,

	/// Whether to minify the generated JavaScript.
	pub Minify:bool,

	/// Whether the emitted modules are generated output: format and stamp
	/// them.
	pub Generated:bool,

	/// Whether to compile in parallel.
	pub Parallel:bool,

	/// Path fragments the compile skips.
	pub Exclude:Vec<String>,

	/// Compile-time global defines (`KEY=VALUE`): each becomes a `Global`
	/// fold rule applied to the emitted JavaScript.
	pub Define:Vec<String>,

	/// File of `KEY=VALUE` defines, one per line.
	pub DefineFile:Option<String>,
}

/// Turn `KEY=VALUE` define arguments into fold rules: a dotted key
/// (`import.meta.env.Render`) becomes an `Object`/`Member` rule on the
/// receiver text before the last dot; a bare key (`__DEV__`) becomes a
/// `Global` rule.
fn Defines(Define:&[String]) -> Vec<crate::Define::Rule> {

	Define
		.iter()
		.filter_map(|Each| {
			let (Key, Value) = Each.split_once('=')?;

			let Key = Key.trim();

			if Key.is_empty() {
				return None;
			}

			let Literal = Value.trim().to_string();

			match Key.rsplit_once('.') {
				Some((Object, Member)) if !Object.is_empty() => {
					Some(crate::Define::Rule {
						Source:String::new(),

						Export:String::new(),

						Member:Member.to_string(),

						Object:Object.to_string(),

						Global:String::new(),

						Literal,
					})
				},

				_ => {
					Some(crate::Define::Rule {
						Source:String::new(),

						Export:String::new(),

						Member:String::new(),

						Object:String::new(),

						Global:Key.to_string(),

						Literal,
					})
				},
			}
		})
		.collect()
}

/// Run `Compile`: one build over the selected root.
pub async fn Fn(Compile:&Struct) -> anyhow::Result<()> {

	Compiler::Run::Fn(
		Configuration::Compile::Struct {
			Config:Options::Fn(
				&Compile.Target,

				&Compile.Module,

				Compile.SourceMaps,

				Compile.UseDefineForClassFields,

				Compile.Minify,

				Compile.Generated,
			),

			Entry:vec![vec![Compile.Input.clone()]],

			Exclude:Compile.Exclude.clone(),

			Output:Compile.Output.clone(),

			// The separator and the suffix are not flags: the default
			// carries both, so a caller cannot set them to a value the
			// walker would not match.
			..Configuration::Compile::Struct::default()
		},

		Compile.Parallel,
	)
	.await?;

	// The store's fold rules (`Freeze` rows for the active variant) apply to
	// the emitted JavaScript, the same pass `Server` runs on its tree.
	let Realised = crate::Apply::Defines(std::path::Path::new(&Compile.Output));

	for Each in &Realised.Refused {
		println!("refused	{}: {}", Each.Module, Each.Reason);
	}

	println!("folded	{} module(s)", Realised.Written.len());

	// Explicit `--Define KEY=VALUE` globals: applied after the store rules so
	// a build script can set the values esbuild used to carry (`__DEV__`,
	// `__INCREMENT__`, ...).
	let mut Raw = Compile.Define.clone();

	if let Some(File) = &Compile.DefineFile {
		let Text = std::fs::read_to_string(File)?;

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
	for (Define, Env, Default, Kind) in Common::Build::Define::Table {
		let Value = match *Kind {
			"Dev" => match *Define {
				"__DEV__" => Common::Build::Dev::Value().to_string(),

				"__TRACK_DISPOSABLES__" => {
					Common::Build::Dev::Track_Value().to_string()
				},

				_ => continue,
			},

			"Build" => format!("{:?}", Common::Build::Increment::Value()),

			"Env" => format!(
				"{:?}",
				std::env::var(Env)
					.ok()
					.unwrap_or_else(|| (*Default).to_string())
			),

			_ => continue,
		};

		let Prefix = format!("{Define}=");

		if !Raw
			.iter()
			.any(|Each| Each.trim_start().starts_with(&Prefix))
		{
			Raw.push(format!("{Define}={Value}"));
		}
	}

	let Extra = Defines(&Raw);

	if !Extra.is_empty() {
		let Folded =
			crate::Apply::Fold(std::path::Path::new(&Compile.Output), &Extra);

		for Each in &Folded.Refused {
			println!("refused	{}: {}", Each.Module, Each.Reason);
		}

		println!("defined	{} module(s)", Folded.Written.len());
	}

	Ok(())
}
