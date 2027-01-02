//! # Test::Build::Extension: compile and stage the upstream extension-host suites
//!
//! ## Contract
//!
//! - `Catalog::Compiles::Const`: the upstream extension source roots the extension-host test
//!   suites live in and the extension `out/` directories they compile to. The
//!   product extension compile excludes `/test/` (and excludes
//!   `vscode-api-tests` entirely), so the stage owns these outputs:
//!   `vscode-api-tests/src` compiles as one tree (product entry, shared
//!   `memfs`/`utils`, and both test folders) to `vscode-api-tests/out`; the six
//!   other extensions compile their whole test source directory to `out/test`.
//!   `typescript-language-features` compiles `src/test` (not only
//!   `src/test/unit`) so the shared `testUtils.ts` / `suggestTestHelpers.ts` /
//!   test runner `index.ts` helpers land beside `out/test/unit`; its `smoke/`
//!   subtree is skipped because the web integration invocation runs only
//!   `--extensionTestsPath=out/test/unit`.
//! - `Catalog::Suites::Const`: the eight upstream `scripts/test-web-integration` invocations:
//!   the extension development path, compiled tests path, workspace fixture and
//!   source root of each. `Manifest::Manifest_Value::Fn` emits one row per suite and, per
//!   row, the complete launch contract derived from the same `Catalog::Suite::Struct`
//!   (`Launch::Resolve_Workspace_Kind::Fn`, `Launch::Resolve_Proposed_API_Grants::Fn`,
//!   `Launch::Compose_Launch_Arguments::Fn`, `Launch::Compose_Web_Payload_Pairs::Fn`):
//!   `launch.arguments` is the exact `Mountain Open` argv with every path
//!   relative to `<Target>`, `launch.proposedApi` the `--EnableProposedAPI`
//!   grants, `launch.workspaceKind` `folder` / `workspace` / `temporary` (a
//!   temporary suite gets a fresh empty folder from the launcher, matching
//!   upstream `mktemp -d`), and `launch.payload` the upstream served-workbench
//!   `payload` pairs. A launcher reads these rows instead of hand-building
//!   flags.
//! - `Catalog::Carries::Const`: the verbatim `vscode-api-tests` extension manifest, workspace
//!   fixtures and `.code-workspace` file the runner passes to the workbench.
//! - `Catalog::Runner::Const`: the upstream CommonJS test runner closure (`test/package.json`,
//!   `test/integration/electron/testrunner.js` and its declaration), staged
//!   into `<Target>/test` so every extension `index.js` resolves
//!   `../../../../test/integration/electron/testrunner`.
//! - `Run::Fn(<Target>, <Dependency>, <Out>, <Config>) -> anyhow::Result<Report>`:
//!   when `<Dependency>/extensions` exists, cleans the declared test-only
//!   extension outputs, compiles every `.ts` source below each compile root
//!   with the extension test policy (product dialect, `commonjs` module
//!   spelling and CommonJS TS transform so `export =` is lowered, source maps
//!   on, minify/mangle off, comments on), then converts each output tree to
//!   CommonJS through Rolldown preserved modules (parent-relative imports that
//!   leave the compile root stay external, so product `out/` siblings are
//!   required at runtime and never rewritten or inlined). OXC leaves plain ESM
//!   `import`/`export` syntax after the CommonJS TS transform, so the Rolldown
//!   pass is required; it emits the `_virtual/_rolldown/runtime*.js` helper,
//!   which is recorded as a generated row. Stale OXC maps are removed (the
//!   certified outputs are CommonJS modules, not mapped ESM), Rolldown's
//!   absolute module-path comments are stripped so output bytes do not depend
//!   on the staging path, and every converted `.js` output begins with a `"use
//!   strict";` directive (Rolldown omits it for these modules while upstream
//!   `tsc` emits it; the web extension host evaluates the module body with `new
//!   Function`, so without the directive strict-mode assignments silently
//!   no-op).
//! - Also copies `Catalog::Carries::Const` and `Catalog::Runner::Const` verbatim into `<Target>` and returns
//!   the typed `Report::Model::Struct` (`Modules`, `Fixtures`, `Runner`, `Cached`,
//!   `Converted`). An absent `<Dependency>/extensions` directory returns the
//!   empty report (synthetic unit-only trees keep their existing stage).
//! - `Manifest::Manifest_Value::Fn(<Report>, <Unavailable>) -> serde_json::Value`: the
//!   additive `extensions` block of `vs/land-test/manifest.json`: suites, test
//!   rows with `module`, `suite`, `extension`, `source`, `output`, `provenance`
//!   (`sourceSHA256`, `outputSHA256`, `map:false`), `runtime.available/reason`,
//!   helper rows, generated helper rows, carried fixture rows, runner rows, the
//!   `nodePath` runner expectation and summary counts. Every suite row also
//!   carries its `launch` contract (`arguments`, `payload`, `proposedApi`,
//!   `workspaceKind`) so the packaged or served variant launches the suite with
//!   the stock workbench test runner. A missing runner package marks every test
//!   row unavailable; a missing per-module test-only package marks that module
//!   unavailable.
//! - `MUST` write only below `<Target>`: extension outputs, the test-only
//!   `vscode-api-tests` tree, `<Target>/test/**`; product extension `out/`
//!   modules and product `node_modules` are never touched.
//! - `MUST NOT` run without `TestStage`: this module is declared only below
//!   `Test::Build`, which is compiled only with the off-by-default `TestStage`
//!   feature and called only from `Test::Build::Run::Fn_With`.
//!
//! ## Limits
//!
//! - Compiles and stages only; execution belongs to the upstream
//!   `test/integration/browser` payload and the extension host: the launcher
//!   starts the packaged or served workbench with the suite's `launch`
//!   arguments/payload, the stock workbench `_handleExtensionTests` calls
//!   `$extensionTestsExecute` on the extension host and exits through
//!   `nativeHost:exit` with the runner's exit code. The runner must expose
//!   `<Target>/test-runtime/node_modules` to Node's CommonJS resolution
//!   (`NODE_PATH`, recorded as `runner.nodePath`) because extension test
//!   modules and `test/integration/electron/testrunner.js` do not sit below a
//!   merged test fixture root.
//! - The extension test output is CommonJS only; no per-module source map is
//!   claimed for the converted modules (`map:false`).
//! - `@vscode/internal-github`, `node-forge` and `straightforward` are not in
//!   the workspace pnpm store today; `Test::Stage::Runtime` reports the
//!   affected modules unavailable in the manifest instead of installing them.
//! - Records one `Rest.Test.Extension` `Hosted::Stage` row around the bounded
//!   worker batch and one `Rest.Asset.Carry` row around the verbatim fixture
//!   and runner copy, exposing wall, CPU and peak working set for the Compiler
//!   and Asset workloads; telemetry is best-effort observation and never
//!   changes the emitted modules, fixtures or returned errors.
//!
//! ## Structure
//!
//! - Declares the leaves under `Extension/`: `Catalog` (`Compile`/`Compiles`
//!   compile roots, `Suite`/`Suites` suites, `Carry`/`Carries` fixtures,
//!   `Runner` runner closure), `Launch` (the four derived launch helpers),
//!   `Policy` (`Config`, `Fingerprint`, `Version`), `Plan` (`Entry`, `Plan`,
//!   `Output_Relative`, `Suite_Of`), `Row` (`Module_Row`, `File_Row`), `Report`
//!   (`Model`, `Empty`, `Tests`, `Helpers`, `Generated`, `Compiled`, `Is_Empty`),
//!   `Stage` (`Clean`, `Copy_One`, `Carry`, `Collect_Js`, `Copy_Js`), `Convert`
//!   (`Convert_Tree`, `Remove_Maps`), `Syntax` (`Has_Esm_Syntax`, `Esm_Heuristic`,
//!   `Detector`, `Has_Strict_Directive`, `Ensure_Strict`), `Run` (`Fn`) and
//!   `Manifest` (`Compile_Of`, `Manifest_Value`).

pub mod Catalog;

pub mod Convert;

pub mod Launch;

pub mod Manifest;

pub mod Plan;

pub mod Policy;

pub mod Report;

pub mod Row;

pub mod Run;

pub mod Stage;

pub mod Syntax;
