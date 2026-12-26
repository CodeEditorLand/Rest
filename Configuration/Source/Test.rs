//! # Test: opt-in upstream VS Code test staging (`LandTestMode`)
//!
//! ## Contract
//!
//! - `Gate::Enabled::Fn()`: true only when `LandTestMode` is `1`, `on`, `true`
//!   or `yes` (trimmed, case-insensitive).
//! - `Gate::Roots::Fn()`: the upstream test roots to stage — `LandTestRoots`
//!   (comma-separated) or `vs/base/test/common` by default.
//! - `Gate::Exclude::Fn()`: the product exclusion list without `/test/`, so a
//!   test compile skips `node_modules` and `.d.ts` but keeps test modules.
//! - `Stage::Run::Fn(<Paths>, <Config>)`: for every root, compiles
//!   `<Dependency>/<Source>/<root>` into `<Target>/<Out>/<root>` with the
//!   product compiler options, carries that root's non-code fixtures, stages
//!   the `vs/land-test/` harness from `Sky/Source/Workbench/TestHarness`, and
//!   writes `vs/land-test/manifest.json`.
//! - `MUST NOT` change a default build: `Server::Run::Fn` calls the stage only
//!   when `Gate::Enabled::Fn()` is true, so with `LandTestMode` unset no test
//!   module, harness file or manifest is written (mechanism: the single call
//!   site is behind the gate).
//! - `MUST` write only under `<Target>/<Out>` (`Paths.Target` is the staging
//!   root during `Server::Run::Fn`), so the final tree is still replaced only
//!   by `Staging::Swap::Fn` (mechanism: every leaf joins onto
//!   `Paths.Target`/`Paths.Out`).
//! - Refuses an invalid root, a missing harness directory or a compile
//!   diagnostic as `Err` (mechanism: `anyhow::Result` and `?`).
//!
//! ## Limits
//!
//! - Compiles and stages only; it does not execute tests or evaluate
//!   JavaScript. Execution belongs to the `vs/land-test/` harness driven over
//!   DebugREPL `eval` (see `land-app-testing/references/ms-test-repl-plan.md`).
//! - No Cargo feature gates this: the gate is the `LandTestMode` environment
//!   variable, read once by `Server::Run::Fn`. The code is compiled into every
//!   Rest binary but reaches no output unless the variable is set.
//! - Only `Rest Server` runs the stage; the `Rest Compile` and `Rest Walk`
//!   verbs are unchanged and never stage tests or the harness.
//! - Fixtures are carried for the selected roots only; a test that reads a file
//!   outside its root needs that root added to `LandTestRoots`.
//! - The product gate (`Server::Gate::Exclude::Const`), the fact scan
//!   (`Fact::Scan::File::Is_Test`) and every product rewrite pass still exclude
//!   tests; the stage runs after all of them and is the one opt-in seam that
//!   adds tests back.
//!
//! Because: the upstream suite is excluded from the product tree at every
//! seam; an opt-in stage at the end of `Server::Run::Fn` is the one place
//! that can add it back without weakening the product exclusions.

pub mod Gate;

pub mod Stage;

pub use Gate::*;

pub use Stage::*;
