//! # Test::Build::Run: the Rest-owned build-time import of the Microsoft/VS Code upstream tests
//!
//! ## Contract
//!
//! - `Fn(<Target>, <Dependency>, <Out_Directory>, <Source_Dir>, <Config>) ->
//!   anyhow::Result<Summary>`: reads the selection from `Test::Gate::Roots::Fn`
//!   (`LandTestRoots`: explicit roots, default `vs/base/test/common`, or the
//!   full-suite selector `all`/`unit`), resolves it against the pinned upstream
//!   source, and runs the one build program:
//!   1. `Test::Build::Plan::Fn` discovers and hashes every selected file;
//!   2. `Test::Build::Config::Fn` derives the test compile policy (product
//!      dialect, source maps on, no minify/mangle, comments on);
//!   3. `Test::Build::Compile::Clean` removes stale test outputs for the
//!      selected roots;
//!   4. `Test::Build::Compile::Fn` compiles every TypeScript test/helper at
//!      build time through Rest's OXC pipeline on the memory-aware Hosted
//!      compiler worker pool (`LandTestJobs` override), reusing the
//!      content-addressed compile cache, and carries fixtures/JavaScript tests
//!      verbatim;
//!   5. `Test::Stage::Rewrite::Outputs` applies the shared `Realize` syntax
//!      transforms with the active product fold rules (`Define::Rules::Fn` for
//!      `ProductFlavor`), so test modules receive the same compile-time defines
//!      as the product tree; no test-only source rewrite exists;
//!   6. `Test::Stage::Harness::Fn` stages the real-Mocha harness assets;
//!   7. `Test::Stage::Runtime::Fn` stages curated `src/` fixtures and test-only
//!      packages (`test-runtime.json`, schema 1);
//!   8. `Test::Build::Extension::Run::Fn` compiles the eight upstream extension-host
//!      test suites into their extension `out/` trees as CommonJS (Rolldown
//!      preserved-module conversion), carries the `vscode-api-tests` extension
//!      manifest and workspaces plus `test/package.json` and
//!      `test/integration/electron/testrunner.js`, and returns the typed
//!      extension report;
//!   9. `Test::Stage::Manifest::{Fn_With_Build, Fn_With_Build_And_Extensions}`
//!      writes `manifest.json` (schema 2) with per-module source/output SHA-256
//!      provenance, the top-level `build` block and, when extension suites were
//!      staged, the additive `extensions` block;
//!   10. `Test::Build::Artifact::{Assemble, Write}` writes the
//!       content-addressed
//!      `test-build.json` (including the `extensions` block) and the canonical
//!      `Land.Certificate/1` `test-build.certificate.json` (`BuildOnly`,
//!      root = staging `<Target>`), certifying extension modules, fixtures and
//!      runner files beside the unit modules.
//!   It returns the typed `Summary`; it never executes a test.
//! - `Fn_With(..., <Selected>)`: the same program with an explicit root
//!   selection, for tests and callers that already resolved the selector.
//! - `MUST` write only below `<Target>` (`<Target>/<Out_Directory>`,
//!   `<Target>/src`, `<Target>/test-runtime`, `<Target>/test-runtime.json`,
//!   `<Target>/extensions/<extension>/out/...`,
//!   `<Target>/extensions/vscode-api-tests/...`, `<Target>/test/**`) so
//!   `Server::Run::Fn` publishes the tree only through `Staging::Swap::Fn`.
//! - `MUST` refuse a missing selected root, a compile diagnostic, a refused
//!   transform, a missing harness asset, a failed invariant, or a certificate
//!   verification/freshness problem as `Err` before anything is published.
//! - `MUST` be default-off: this module exists only with the off-by-default
//!   `TestStage` Cargo feature, and its only production call site is behind
//!   `LandTestMode` in `Server::Run::Fn` (via `Test::Stage::Run::Fn`).
//!
//! ## Limits
//!
//! - One-shot synchronous build body; the async `Test::Stage::Run::Fn` wrapper
//!   runs it on Tokio's blocking pool. It carries no cancellation token or
//!   deadline of its own.
//! - The compile cache lives in the shared cache base
//!   (`Hosted::Cache::Shared::Root`), not inside `<Out>`, so a clean staging
//!   run and other worktrees or agents reuse verified compiled modules.
//! - The runtime companion's package staging is owned by `Test::Stage::Runtime`
//!   and runs only from the local pnpm store; no network install happens here.

use crate::Configuration;

/// Build the selected upstream tests into the staging tree and return the
/// summary.
pub fn Fn(
	Target: &str,

	Dependency: &str,

	Out_Directory: &str,

	Source_Dir: &str,

	Config: &Configuration::Request::Compiler::RequestCompilerRow,
) -> anyhow::Result<super::Summary::Summary> {
	let Selected = crate::Test::Gate::Roots::Fn()?;

	Fn_With(Target, Dependency, Out_Directory, Source_Dir, Config, &Selected)
}

/// Build with an explicit root selection (no process-environment read).
pub fn Fn_With(
	Target: &str,

	Dependency: &str,

	Out_Directory: &str,

	Source_Dir: &str,

	Config: &Configuration::Request::Compiler::RequestCompilerRow,

	Selected: &[String],
) -> anyhow::Result<super::Summary::Summary> {
	let Out = crate::Join!(Target, Out_Directory);

	let Source = crate::Join!(Dependency, Source_Dir);

	let Full = crate::Test::Gate::Roots::Is_Full(Selected);

	let Roots = crate::Test::Gate::Roots::Resolve(&Source, Selected)?;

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

	let Plan = super::Plan::Fn(&Source, &Roots, &Exclude)?;

	let Test_Config = super::Config::Fn(Config);

	let Defines = Active_Defines();

	let Jobs = super::Jobs::Fn();

	super::Compile::Clean(&Out, &Roots, Full)?;

	let Compiled = super::Compile::Fn(&Source, &Out, &Plan, &Test_Config)?;

	let Outputs: Vec<String> =
		Compiled.Entries.iter().map(|Each| Each.Output.clone()).collect();

	let Rewritten =
		crate::Test::Stage::Rewrite::Outputs(&Out, &Outputs, &Defines)?;

	let Tests = Compiled.Entries.iter().filter(|Each| Each.Test).count();

	let Helpers = Compiled.Entries.len().saturating_sub(Tests);

	println!(
		"test-mode\tcompiled {Tests} test(s) + {Helpers} helper(s) in {} \
		 root(s) -> {Out} ({Rewritten} module(s) rewritten, {} fixture(s) \
		 carried, {} cached on {Jobs} worker(s))",
		Roots.len(),
		Compiled.Carried,
		Compiled.Cached,
	);

	let Staged = crate::Test::Stage::Harness::Fn(&Out)?;

	let Runtime = crate::Test::Stage::Runtime::Fn(
		Target,
		Dependency,
		&crate::Test::Stage::Runtime::Store(Dependency),
	)?;

	let Extensions = super::Extension::Run::Fn(Target, Dependency, &Out, Config)?;

	let Selector = match Full {
		true => "all",

		false => "explicit",
	};

	let Assembled = super::Artifact::Assemble(
		Target,
		&Out,
		&Source,
		Selector,
		&Roots,
		&Plan,
		&Compiled,
		&Test_Config,
		&Defines,
		&Extensions,
	)?;

	let Legacy = crate::Test::Stage::Compile::Report {
		Carried: Compiled.Carried,

		Compiled: Compiled
			.Entries
			.iter()
			.map(|Each| {
				crate::Test::Stage::Compile::Compiled {
					Module: Each.Module.clone(),

					Output: Each.Output.clone(),

					Source: Each.Source.clone(),

					Test: Each.Test,
				}
			})
			.collect(),
	};

	let Build_Info = crate::Test::Stage::Manifest::Build_Info {
		Artifact: super::Program::Artifact_Relative_Out.to_string(),

		Certificate: super::Program::Certificate_Relative_Out.to_string(),

		Config_Digest: Assembled.Config_Digest.clone(),

		Digest: Assembled.Artifact_Digest.clone(),

		Plan_Digest: Assembled.Plan_Digest.clone(),
	};

	let (Modules, Manifest_Text) = match Extensions.Is_Empty() {
		true => {
			crate::Test::Stage::Manifest::Fn_With_Build(
				&Out,
				&Source,
				&Roots,
				Selector,
				&Legacy,
				crate::Test::Stage::Harness::Files,
				&Runtime.Unavailable,
				&Build_Info,
			)?
		},

		false => {
			let Extension_Manifest = super::Extension::Manifest::Manifest_Value::Fn(
				&Extensions,
				&Runtime.Extension_Unavailable,
			);

			crate::Test::Stage::Manifest::Fn_With_Build_And_Extensions(
				&Out,
				&Source,
				&Roots,
				Selector,
				&Legacy,
				crate::Test::Stage::Harness::Files,
				&Runtime.Unavailable,
				&Build_Info,
				&Extension_Manifest,
			)?
		},
	};

	let Written = super::Artifact::Write(
		Target,
		&Out,
		&Assembled,
		&Manifest_Text,
		&Runtime,
		Rewritten,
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

	println!(
		"test-mode\tbuilt test artifact ({} module(s), {} fixture(s), {} \
		 map(s)) -> {Out}/{} \\ certificate {Out}/{} \\ digest {}",
		Assembled.Modules.len(),
		Assembled.Fixtures.len(),
		Assembled.Maps,
		Written.Artifact_Path,
		Written.Certificate_Path,
		Assembled.Artifact_Digest,
	);

	if !Extensions.Is_Empty() {
		println!(
			"test-mode\textensions staged {} suite(s), {} test(s), {} \
			 helper(s), {} generated helper(s), {} fixture(s), {} runner \
			 file(s) -> {Target}/extensions ({}, {} converted tree(s), {} \
			 cached)",
			Extension_Suite_Count(),
			Extensions.Tests(),
			Extensions.Helpers(),
			Extensions.Generated(),
			Extensions.Fixtures.len(),
			Extensions.Runner.len(),
			Extensions.Compiled(),
			Extensions.Converted,
			Extensions.Cached,
		);
	}

	Ok(super::Summary::Summary {
		Artifact_Digest: Assembled.Artifact_Digest.clone(),

		Artifact_Path: Written.Artifact_Path,

		Cached: Compiled.Cached,

		Carried: Compiled.Carried,

		Certificate_Digest: Written.Certificate_Digest,

		Certificate_Path: Written.Certificate_Path,

		Compiled: Compiled.Entries.len(),

		Config_Digest: Assembled.Config_Digest.clone(),

		Defines_Digest: Assembled.Defines_Digest.clone(),

		Extension_Fixtures: Extensions.Fixtures.len(),

		Extension_Generated: Extensions.Generated(),

		Extension_Helpers: Extensions.Helpers(),

		Extension_Runner: Extensions.Runner.len(),

		Extension_Suites: match Extensions.Is_Empty() {
			true => 0,

			false => Extension_Suite_Count(),
		},

		Extension_Tests: Extensions.Tests(),

		Fixtures: Runtime.Fixtures.len(),

		Harness: Staged,

		Helpers,

		Jobs,

		Modules,

		Packages: Runtime.Modules.len(),

		Plan_Digest: Assembled.Plan_Digest.clone(),

		Rewritten,

		Tests,

		Unavailable: Runtime.Unavailable.len(),
	})
}

/// The number of declared upstream extension-host suites.
fn Extension_Suite_Count() -> usize { super::Extension::Catalog::Suites::Const.len() }

/// The active product fold rules (`Platform`/`Define`/`Product`/`Folder`),
/// scoped to `ProductFlavor` when set — the same owner the product build uses.
fn Active_Defines() -> Vec<crate::Define::Rule::DefineRuleRow> {
	let Variant = crate::Define::Variant::Fn();

	let Store = crate::CLI::Run::Service::Store::Path();

	match crate::Define::Rules::Fn(
		std::path::Path::new(&Store),
		Variant.as_deref(),
	) {
		Ok(Each) => Each,

		Err(Cause) => {
			println!("refused\tfreeze rules: {Cause}");

			Vec::new()
		},
	}
}
