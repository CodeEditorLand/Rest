//! # Land: compile Land's own Element TypeScript with this compiler
//!
//! ## Contract
//!
//! - `Fn() -> anyhow::Result<()>`: walks Land's own `Element/` tree, compiles
//!   it into `Element/Rest/Target/Land` with
//!   `Configuration::Request::Profile::RequestProfile` options and applies the store's
//!   `Freeze` defines to the emitted JavaScript.
//! - `MUST` use `Layout::Land` for the paths and `Flag!("SourceMaps")` for the
//!   source-map gate (mechanism: single call each).
//! - `MUST` exclude `node_modules`, `/Target/`, `/Dependency/`,
//!   `/Documentation/` and `/Test/` fragments from the walk (mechanism:
//!   `Exclude` list).
//! - Refuses a failed compile as success: `Compiler::Lifecycle::Run::Fn::Fn`
//!   returns an error when any file fails (mechanism: `Result` + `?`).
//! - `MUST` report refused define folds by module and reason and print the
//!   folded module count (mechanism: `Apply::Defines::Fn` outcome loop).
//!
//! ## Limits
//!
//! - Does not report a per-file failure beyond
//!   `Compiler::Lifecycle::Run::Fn::Fn`'s error; the verb returns the error
//!   rather than continuing.
//! - Does not replace the other Elements' own toolchains; it is the
//!   self-consumption probe.
//!
//! Because: the compiler that compiles the pinned editor never compiles the
//! editor's own source; running the same parse, transform and codegen over
//! Land's own files exposes a Rest defect on the code that owns Rest.

/// Compile Land's own Element TypeScript into `Element/Rest/Target/Land`.
pub async fn Fn() -> anyhow::Result<()> {

	let Paths = Layout::Land::Fn();

	let SourceMaps = Flag!("SourceMaps");

	let Minify = Flag!("Minify");

	let StripComments = Flag!("StripComments");

	let Mangle = Flag!("Mangle");

	let Root = Join!(Paths.Dependency, Paths.Source);

	let Output = Join!(Paths.Target, Paths.Out);

	let Profile = Configuration::Request::Profile::Fn::Fn(
		Paths.Dependency,

		SourceMaps,

		Minify,

		StripComments,

		Mangle,
	);

	println!("{}", Configuration::Request::Profile::Line::Fn(&Profile));

	println!(
		"land\troot={Root}\toutput={Output}\tsourceMap={}",

		Profile.Config.SourceMap
	);

	Compiler::Lifecycle::Run::Fn::Fn(
		Configuration::Request::Compile::RequestCompileRow {
			Config: Profile.Config,

			// Generated trees, vendored dependencies and test harnesses are not
			// Land's product source; the fragment match is the compile walk's
			// own rule.
			Entry: vec![vec![Root]],

			Exclude: vec![
				String::from("node_modules"),
				String::from("/Target/"),
				String::from("/Dependency/"),
				String::from("/Documentation/"),
				String::from("/Test/"),
			],

			Output: Output.clone(),

			..Configuration::Request::Compile::RequestCompileRow::default()
		},

		true,
	)
	.await?;

	// The store's fold rules (`Freeze` rows for the active variant) apply to
	// the emitted JavaScript, the same pass `server` runs on its tree.
	let Realised = crate::Apply::Defines::Fn(std::path::Path::new(&Output));

	for Each in &Realised.Refused {
		println!("refused	{}: {}", Each.Module, Each.Reason);
	}

	println!("folded	{} module(s)", Realised.Written.len());

	Ok(())
}

use crate::{Compiler, Configuration, Layout};
