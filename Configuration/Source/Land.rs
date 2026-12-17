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
//! own source: Land's TypeScript Elements (Sky, Wind, Cocoon, Worker, Output)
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
//! - A hardcoded gate: `SourceMaps` is read once, as in `Server`.

use crate::{Compiler, Configuration, Layout};

/// Compile Land's own Element TypeScript into `Element/Rest/Target/Land`.
pub async fn Fn() -> anyhow::Result<()> {
	let Paths = Layout::Land::Fn();

	let SourceMaps = Flag!("SourceMaps");

	let Root = Join!(Paths.Dependency, Paths.Source);

	// Land's root declares no tsconfig of its own; each Element does. A
	// missing declaration falls back to Rest's default, deliberately.
	let Declared =
		Configuration::Effective::Fn(std::path::Path::new(Paths.Dependency));

	let mut Config = match &Declared {
		Some(Each) => Configuration::Compiler::Struct::From(Each),

		None => Configuration::Compiler::Struct::default(),
	};

	Config.SourceMap = SourceMaps;

	println!(
		"land\troot={Root}\toutput={}\tsourceMap={}",
		Join!(Paths.Target, Paths.Out),
		Config.SourceMap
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

		Config,

		Output:Join!(Paths.Target, Paths.Out),

		..Configuration::Compile::Struct::default()
	};

	Compiler::Run::Fn(Options, true).await?;

	Ok(())
}
