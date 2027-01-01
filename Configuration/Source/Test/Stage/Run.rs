//! # Test::Stage::Run: the async entry point of Rest's build-time upstream test import
//!
//! ## Contract
//!
//! - `Fn(<Paths>, <Config>) -> anyhow::Result<()>`: the single call site from
//!   `Server::Run::Fn` (behind `TestStage` + `LandTestMode`). It clones the
//!   layout strings and compiler config and runs `Test::Build::Run::Fn` on
//!   Tokio's blocking pool through `tokio::task::spawn_blocking`; a worker
//!   panic is surfaced as an `Err`, and every leaf's typed `anyhow::Result`
//!   outcome is returned unchanged.
//! - `Test::Build::Run::Fn(<Target>, <Dependency>, <Out_Directory>,
//!   <Source_Dir>, <Config>)` is the one owner of the stage body: it resolves
//!   the selection (`Test::Gate::Roots::Fn`: `LandTestRoots` explicit roots,
//!   default `vs/base/test/common`, or the full-suite selector `all`/`unit`),
//!   expands the full selector over `<Dependency>/<Source>/vs`, removes stale
//!   test outputs under `<Target>/<Out>`, compiles every selected root into
//!   `<Target>/<Out>/vs/...` through `Test::Build::{Plan,Config,Compile}`
//!   (bounded parallel OXC compile with source maps forced on, product dialect,
//!   content-addressed compile cache), applies the shared `Realize` syntax
//!   transforms with the active product fold rules (`Test::Stage::Rewrite`),
//!   carries fixtures, stages the harness (`Stage::Harness`), stages the
//!   test-only runtime companion (`Stage::Runtime`: curated `src/` fixtures and
//!   test-only packages, `test-runtime.json` schema 1), writes
//!   `vs/land-test/manifest.json` (schema 2 with per-module provenance and the
//!   `build` block via `Stage::Manifest::Fn_With_Build`, plus the additive
//!   `extensions` block via `Stage::Manifest::Fn_With_Build_And_Extensions`
//!   when `Test::Build::Extension` staged extension-host suites), and writes
//!   `vs/land-test/test-build.json` +
//!   `vs/land-test/test-build.certificate.json` (`Test::Build::Artifact`,
//!   `Land.Certificate/1`, `BuildOnly`).
//! - `MUST` write only below `<Target>`: `Paths.Target` is the staging root
//!   during `Server::Run::Fn`, so the final tree is replaced only by
//!   `Staging::Swap::Fn`.
//! - Refuses a missing selected root, a compile diagnostic, a refused
//!   transform, a missing harness asset, a failed artifact invariant or a
//!   certificate verification/freshness problem as `Err`.
//!
//! ## Limits
//!
//! - Does not run tests and does not touch the live workbench; it prepares the
//!   staged tree the Mountain/Cocoon test programs and `Script/Test` lanes
//!   later execute.
//! - One-shot CLI staging: it carries no cancellation token or deadline of its
//!   own. A failed or interrupted stage leaves the staging root unpublished
//!   because `Server::Run::Fn` returns `Err` before `Staging::Swap::Fn`.
//! - Called only from `Server::Run::Fn`, after every product phase and behind
//!   `Gate::Enabled::Fn`; the whole `Test` module exists only with the
//!   off-by-default `TestStage` Cargo feature. Calling it directly with a
//!   product tree would add test files to that tree.
//! - Prints compiler summaries from `Compiler::Lifecycle::Run::Fn::Fn` before
//!   the stage's own `test-mode` lines; default builds never reach this code.
//!
//! Because: the stage is the single owner of the test-mode additions, it runs
//! after the product passes so those passes never see test modules, and the
//! build-time import/compilation program lives in `Test::Build`, not in this
//! async wrapper.

/// Run the build-time upstream test import on the blocking pool.
pub async fn Fn(
	Paths: &crate::Layout::RestLayoutRow,

	Config: &crate::Configuration::Request::Compiler::RequestCompilerRow,
) -> anyhow::Result<()> {
	let Target = Paths.Target.to_string();

	let Dependency = Paths.Dependency.to_string();

	let Out = Paths.Out.to_string();

	let Source = Paths.Source.to_string();

	let Config = Config.clone();

	tokio::task::spawn_blocking(move || {
		Blocking(&Target, &Dependency, &Out, &Source, &Config)
	})
	.await
	.map_err(|Cause| anyhow::anyhow!("test stage worker: {Cause}"))?
}

/// The synchronous stage body run on the blocking pool.
fn Blocking(
	Target: &str,

	Dependency: &str,

	Out_Directory: &str,

	Source_Dir: &str,

	Config: &crate::Configuration::Request::Compiler::RequestCompilerRow,
) -> anyhow::Result<()> {
	crate::Test::Build::Run::Fn(
		Target,
		Dependency,
		Out_Directory,
		Source_Dir,
		Config,
	)?;

	Ok(())
}
