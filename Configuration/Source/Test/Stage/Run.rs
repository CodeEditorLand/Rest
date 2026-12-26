//! # Test::Stage::Run: the opt-in upstream test stage
//!
//! ## Contract
//!
//! - `Fn(<Paths>, <Config>) -> anyhow::Result<()>`: for each root from
//!   `Gate::Roots::Fn`, compiles `<Dependency>/<Source>/<root>` into
//!   `<Target>/<Out>/<root>` with the product compiler `<Config>` and the test
//!   exclusions (`Gate::Exclude::Fn`), carrying that root's non-code fixtures;
//!   then stages the harness into `<Target>/<Out>/vs/land-test/`, writes
//!   `manifest.json` there, and prints one `test-mode` line per phase.
//! - Refuses a root that does not exist under the source tree, a compile
//!   diagnostic, a missing harness source, or a manifest write failure as `Err`
//!   (mechanism: `anyhow::Result` and `?`).
//! - `MUST` write only under `<Target>/<Out>`: `Paths.Target` is the staging
//!   root when `Server::Run::Fn` calls this, so the final tree is replaced only
//!   by `Staging::Swap::Fn` (mechanism: every path joins onto
//!   `Paths.Target`/`Paths.Out`).
//!
//! ## Limits
//!
//! - Does not run tests and does not touch the live workbench; it prepares the
//!   staged tree the DebugREPL `eval` bridge later drives.
//! - Called only from `Server::Run::Fn`, after every product phase and behind
//!   `Gate::Enabled::Fn`. Calling it directly with a product tree would add
//!   test files to that tree.
//! - Prints compiler summaries from `Compiler::Lifecycle::Run::Fn::Fn` before
//!   the stage's own `test-mode` lines; default builds never reach this code.
//!
//! Because: the stage is the single owner of the test-mode additions, and it
//! runs after the product passes so those passes never see test modules.

/// Compiles the selected test roots and stages the `vs/land-test` harness.
pub async fn Fn(
	Paths:&crate::Layout::Struct,

	Config:&crate::Configuration::Request::Compiler::Struct,
) -> anyhow::Result<()> {

	let Out = crate::Join!(Paths.Target, Paths.Out);

	let Source = crate::Join!(Paths.Dependency, Paths.Source);

	let Roots = crate::Test::Gate::Roots::Fn()?;

	let Exclude = crate::Test::Gate::Exclude::Fn();

	for Root in &Roots {
		let Input = std::path::Path::new(&Source).join(Root);

		let Output = std::path::Path::new(&Out).join(Root);

		if !Input.is_dir() {
			return Err(anyhow::anyhow!(
				"LandTestRoots: root `{Root}` does not exist at {}",

				Input.display()
			));
		}

		let (Compiled, Carried) = crate::Test::Stage::Compile::Fn(
			&Input.to_string_lossy(),

			&Output.to_string_lossy(),

			&Exclude,

			Config,
		)?;

		println!(
			"test-mode\tcompiled {Root} -> {} ({Compiled} file(s), {Carried} \
			 fixture(s) carried)",
			Output.display()
		);
	}

	let Staged = crate::Test::Stage::Harness::Fn(&Out)?;

	let Modules = crate::Test::Stage::Manifest::Fn(
		&Out,

		&Source,

		&Roots,

		crate::Test::Stage::Harness::Files,
	)?;

	println!(
		"test-mode\tstaged vs/land-test ({Staged} harness file(s), {Modules} \
		 module(s) in manifest) \\ roots {}",
		Roots.join(", ")
	);

	Ok(())
}
