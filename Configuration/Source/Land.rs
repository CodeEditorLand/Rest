//! # Land: compile Land's own Element TypeScript with this compiler
//!
//! ## What this is
//!
//! The `land` verb: one walk over Land's own `Element/` tree, compiled by
//! Rest with the same options and the same `SourceMaps` gate as the tree Rest
//! compiles for the other Elements.
//!
//! ## Why it exists
//!
//! The compiler that compiles the pinned editor never compiles the editor's
//! own source: Land's TypeScript Elements (Sky, Wind, Cocoon, Worker)
//! are built by their own toolchains. `Rest land` is the self-consumption
//! probe - the same parse, transform and codegen over Land's own files, into
//! `Element/Rest/Target/Land`, with the same switch for source maps - so a
//! defect in Rest shows up on the code that owns Rest, not only downstream.
//!
//! ## What it refuses
//!
//! - A partial walk reported as a whole: files that fail are counted and
//!   reported by `Compiler::Run`, never skipped silently.
//! - A second layout: the paths come from `Layout::Land`, one value.
//! - A second profile: the options come from `Configuration::Profile`, the same
//!   owner `Server` reads.

use crate::{Compiler, Configuration, Layout};

/// Compile Land's own Element TypeScript into `Element/Rest/Target/Land`.
pub async fn Fn() -> anyhow::Result<()> {
	let Paths = Layout::Land::Fn();

	let SourceMaps = Flag!("SourceMaps");

	let Root = Join!(Paths.Dependency, Paths.Source);

	let Output = Join!(Paths.Target, Paths.Out);

	let Profile = Configuration::Profile::Fn(Paths.Dependency, SourceMaps);

	println!("{}", Configuration::Profile::Line(&Profile));

	println!(
		"land\troot={Root}\toutput={Output}\tsourceMap={}",
		Profile.Config.SourceMap
	);

	let Options = Configuration::Compile::Struct {
		Entry:vec![vec![Root]],

		// Generated trees, vendored dependencies and test harnesses are not
		// Land's product source; the fragment match is the compile walk's
		// own rule.
		Exclude:vec![
			String::from("node_modules"),
			String::from("/Target/"),
			String::from("/Dependency/"),
			String::from("/Documentation/"),
			String::from("/Test/"),
		],

		Config:Profile.Config,

		Output:Output.clone(),

		..Configuration::Compile::Struct::default()
	};

	Compiler::Run::Fn(Options, true).await?;

	// The store's fold rules (`Freeze` rows for the active variant) apply to
	// the emitted JavaScript, the same pass `server` runs on its tree.
	let Realised = crate::Apply::Defines(std::path::Path::new(&Output));

	for Each in &Realised.Refused {
		println!("refused	{}: {}", Each.Module, Each.Reason);
	}

	println!("folded	{} module(s)", Realised.Written.len());

	Ok(())
}
