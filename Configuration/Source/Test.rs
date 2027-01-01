//! # Test: opt-in upstream VS Code test staging (`LandTestMode`)
//!
//! ## Contract
//!
//! - `Gate::Enabled::Fn()`: true only when `LandTestMode` is `1`, `on`, `true`
//!   or `yes` (trimmed, case-insensitive).
//! - `Gate::Roots::Fn()`: the upstream test roots to stage - `LandTestRoots`
//!   (comma-separated explicit directories) or `vs/base/test/common` by
//!   default. The full-suite selector `LandTestRoots=all` (or `unit`) expands
//!   to every `test`/`tests` directory under `<Dependency>/<Source>/vs` that
//!   contains a file, including helper-only test directories and tests outside
//!   a layer directory (`vs/sessions/test/web.test.ts`); the expansion is
//!   sorted and de-duplicated and nested test directories are pruned. Explicit
//!   roots keep their existing validation and order.
//! - `Gate::Exclude::Fn()`: the product exclusion list without `/test/`, so a
//!   test compile skips `node_modules` and `.d.ts` but keeps test modules.
//! - `Stage::Run::Fn(<Paths>, <Config>)`: removes stale test outputs under
//!   `<Target>/<Out>`, compiles the selected roots (`.ts`/`.tsx`/`.mts`/`.cts`
//!   under each root, de-duplicated by source path) into
//!   `<Target>/<Out>/vs/...` with the product compiler options, applies the
//!   test-only syntax transforms (`Stage::Rewrite`: CSS import rewriting,
//!   static-block and worker rewrites, without product payloads), carries
//!   non-code fixtures (and fixture `.tsx`/`.mts`/`.cts` verbatim), stages the
//!   `vs/land-test/` harness from `Sky/Source/Workbench/TestHarness`, stages
//!   the test-only runtime companion (`Stage::Runtime`: curated read-only
//!   upstream `src/` fixtures under `<Target>/src` and test-only packages under
//!   `<Target>/test-runtime/node_modules`, described by
//!   `<Target>/test-runtime.json`), and writes `vs/land-test/manifest.json`
//!   (schema 2) with per-module `runtime.available`/`runtime.reason`.
//! - `Test::Build::Extension`: the eight upstream `test-web-integration`
//!   extension-host suites (`extensions/vscode-api-tests`, the language
//!   features, `emmet`, `git`, `ipynb`, `configuration-editing`) are compiled
//!   from the pinned `extensions/*/src` test roots into the extension `out/`
//!   trees as CommonJS (OXC TypeScript lowering + Rolldown preserved-module
//!   conversion), with the excluded `vscode-api-tests` extension tree, the
//!   upstream `test/integration/electron/testrunner` closure and the extension
//!   test-only packages staged as their runtime companion. Their
//!   rows/provenance live in the additive `extensions` block of `manifest.json`
//!   (schema 2) and `test-build.json`, and in the canonical certificate. The
//!   runner must expose `<Target>/test-runtime/node_modules` to Node
//!   (`NODE_PATH`, recorded as `extensions.runner.nodePath`). Every suite row
//!   carries the derived launch contract (`launch.arguments` = exact
//!   `Mountain Open` argv relative to `<Target>`, `launch.proposedApi`
//!   grants, `launch.workspaceKind` `folder`/`workspace`/`temporary` and
//!   `launch.payload` = upstream served-workbench payload pairs), so a
//!   packaged or served variant launches the stock workbench test runner from
//!   the manifest instead of hand-building flags: the workbench
//!   `_handleExtensionTests` calls `$extensionTestsExecute` on the extension
//!   host and exits through `nativeHost:exit` with the runner's exit code.
//! - `Stage::Manifest` is derived from actual compile outcomes: only compiled
//!   `*.test.ts` modules are listed, each with `module`, `kind`, `layer`,
//!   `source`, `output`, `compiled`, `status`, `bytes`, `host`
//!   (`node`/`browser`/`electron`/`electronOnly` booleans) and `requirements`
//!   (`nodeBuiltin`/`electron`/`sinon`/`sinonTest`/`css`/`fileAccess`/`fixture`
//!   booleans). Modules are sorted by module id. `*.integrationTest.*` files
//!   are not compiled or listed by this unit stage; they are a later suite.
//! - `MUST NOT` change a default build: the whole module is compiled only with
//!   the off-by-default `TestStage` Cargo feature, and `Server::Run::Fn` calls
//!   the stage only when `Gate::Enabled::Fn()` is true. With the feature or
//!   `LandTestMode` off no test module, harness file or manifest is written
//!   (mechanism: `#[cfg(feature = "TestStage")]` on the module and the single
//!   call site, plus the runtime gate). A default Rest binary without the
//!   feature refuses an ambient `LandTestMode` instead of staging anything.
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
//!   JavaScript. Unit execution belongs to the `vs/land-test/` harness driven
//!   over DebugREPL `eval` (see
//!   `land-app-testing/references/ms-test-repl-plan.md`); extension-suite
//!   execution belongs to the packaged/served workbench started with a suite
//!   row's `launch` contract (Maintain Test --Scenario conformance-extension-suites
//!   or the upstream web-integration payload).
//! - Compile-time opt-in: this module exists only with the `TestStage` Cargo
//!   feature (`cargo build -p Rest --features TestStage`), and even then the
//!   runtime `LandTestMode` environment variable must be set; it is read once
//!   by `Server::Run::Fn`. A normal/default Rest binary contains none of this
//!   code and never stages tests or test-only dependencies.
//! - Only `Rest Server` runs the stage; the `Rest Compile` and `Rest Walk`
//!   verbs are unchanged and never stage tests or the harness.
//! - Fixtures are carried for the selected roots and fixture `.tsx`/`.mts`/
//!   `.cts` files under fixture directories verbatim. Tests that read the
//!   upstream `src/` tree directly are served by the curated `<Target>/src`
//!   overlay from `Stage::Runtime` (callback.html, diffing fixtures, agentHost
//!   test-cases, webview pre assets and editTelemetry data), not by a full copy
//!   of upstream `src/`. The Node lane must merge that overlay over its
//!   upstream source fallback; product packaging never copies the sibling
//!   `src/` or `test-runtime/` directories.
//! - `Stage::Runtime` stages test-only packages from the local pnpm virtual
//!   store only. When a strict pin or range (`jschardet` 3.1.4, `asar`,
//!   `@anthropic-ai/claude-agent-sdk`, `@microsoft/dev-tunnels-ssh`) has no
//!   satisfying store version, the affected modules are marked
//!   `runtime.available=false` in the manifest and listed under `unavailable`
//!   in `test-runtime.json`; no network install happens at build time.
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

pub mod Build;

pub use Gate::*;

pub use Stage::*;
