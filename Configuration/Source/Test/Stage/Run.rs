//! # Test::Stage::Run: the opt-in upstream test stage
//!
//! ## Contract
//!
//! - `Fn(<Paths>, <Config>) -> anyhow::Result<()>`: resolves the selection from
//!   `Gate::Roots::Fn` (`LandTestRoots`: explicit roots, default
//!   `vs/base/test/common`, or the full-suite selector `all`/`unit`), expands
//!   the full selector over `<Dependency>/<Source>/vs`, removes stale test
//!   outputs under `<Target>/<Out>`, compiles every selected root into
//!   `<Target>/<Out>/vs/...` with the product compiler `<Config>` and the test
//!   exclusions (`Gate::Exclude::Fn`), applies the test-only syntax transforms
//!   (`Stage::Rewrite`), carries fixtures, then stages the harness into
//!   `<Target>/<Out>/vs/land-test/`, stages the test-only runtime companion
//!   (`Stage::Runtime`: curated read-only `src/` fixtures and test-only
//!   packages under `<Target>/src` and `<Target>/test-runtime`, described by
//!   `<Target>/test-runtime.json`), writes `manifest.json` there (annotating
//!   modules whose test-only package is unavailable), and prints one
//!   `test-mode` line per phase.
//! - Refuses a root that does not exist under the source tree, a compile
//!   diagnostic, a refused test transform, a missing harness source, or a
//!   manifest write failure as `Err` (mechanism: `anyhow::Result` and `?`).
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

	let Selected = crate::Test::Gate::Roots::Fn()?;

	let Full = crate::Test::Gate::Roots::Is_Full(&Selected);

	let Roots = crate::Test::Gate::Roots::Resolve(&Source, &Selected)?;

	let Exclude = crate::Test::Gate::Exclude::Fn();

	for Root in &Roots {
		let Input = std::path::Path::new(&Source).join(Root);

		if !Input.is_dir() {
			return Err(anyhow::anyhow!(
				"LandTestRoots: root `{Root}` does not exist at {}",
				Input.display()
			));
		}
	}

	crate::Test::Stage::Compile::Clean(&Out, &Roots, Full)?;

	let Report = crate::Test::Stage::Compile::Fn(
		&Source, &Out, &Roots, &Exclude, Config,
	)?;

	let Rewritten = crate::Test::Stage::Rewrite::Fn(&Out, &Report.Compiled)?;

	let Tests = R!(Counted(Report.Compiled, |Each| Each.Test));

	let Helpers = Report.Compiled.len().saturating_sub(Tests);

	println!(
		"test-mode\tcompiled {Tests} test(s) + {Helpers} helper(s) in {} root(s) \
		 -> {Out} ({Rewritten} module(s) rewritten, {} fixture(s) carried)",
		Roots.len(),
		Report.Carried
	);

	let Staged = crate::Test::Stage::Harness::Fn(&Out)?;

	let Runtime = crate::Test::Stage::Runtime::Fn(
		&Paths.Target,
		Paths.Dependency,
		&crate::Test::Stage::Runtime::Store(Paths.Dependency),
	)?;

	let Selector = match Full {
		true => "all",

		false => "explicit",
	};

	let Modules = crate::Test::Stage::Manifest::Fn(
		&Out,
		&Source,
		&Roots,
		Selector,
		&Report,
		crate::Test::Stage::Harness::Files,
		&Runtime.Unavailable,
	)?;

	println!(
		"test-mode\tstaged vs/land-test ({Staged} harness file(s), {Modules} \
		 module(s) in manifest) \\ selector {Selector} \\ roots {} \\ \
		 runtime ({} fixture(s), {} package(s), {} unavailable module(s))",
		match Full {
			true => format!("{} discovered", Roots.len()),

			false => Roots.join(", "),
		},
		Runtime.Fixtures.len(),
		Runtime.Modules.len(),
		Runtime.Unavailable.len(),
	);

	Ok(())
}
