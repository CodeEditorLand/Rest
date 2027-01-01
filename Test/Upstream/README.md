# Rest upstream test ownership (`Element/Rest/Test/Upstream`)

Rest owns the upstream VS Code / Microsoft test suite: the opt-in build-time
compilation and staging of upstream unit tests, the staged manifest, fixtures
and test-only runtime packages, the audited applicability overlay, and the
Electron oracle. This directory holds the **owner-local entry programs and
contracts**; the execution lanes themselves live once in the shared runtime
harness under `Script/Test/` and are never copied here.

| Path                                 | Owner role                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| ------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Build.ps1`                          | Opt-in build of the upstream test tree: compiles `Rest` + `Maintain` with the off-by-default `TestStage` Cargo feature, then runs `Maintain Build` with `LandTestMode=1` and `LandTestRoots` for one debug profile. Default-off, release-refusing, never a lifecycle hook.                                                                                                                                                                                                                                                                                                                                                                                  |
| `Run.mjs`                            | Per-suite runner entry: supplies Rest defaults (`--out Element/Rest/Target/Microsoft/VSCode/out/vs`, `--applicability-profile Test/Upstream/Applicability/land.json`) and delegates to the shared `Script/Test/run.mjs` CLI for all lanes. Contains no runner logic.                                                                                                                                                                                                                                                                                                                                                                                        |
| `Automate.mjs`                       | Single opt-in automation entry point: runs `--prepare` (TestStage `Rest.exe Server` staging), `--node`, `--electron-oracle` (check/stage/run/diff), `--browser`, `--server-smoke` and `--conformance` (packaged conformance scenarios through `Maintain Test --Scenario`) in a fixed order, checks prerequisites, enforces wall-clock timeouts, classifies failures (`land-regression` / `upstream-baseline` / `blocked` / `indeterminate`) and writes one `summary.json` + `summary.md` under `Target/tmp/land-test/automation/<timestamp>/` (or `--report-directory`). Delegates every stage to the existing programs below; contains no test assertions. |
| `Automation/selftest.mjs`            | Self-tests for `Automate.mjs` (`node Element/Rest/Test/Upstream/Automation/selftest.mjs`); Node built-ins and temp fixtures only, never stages or launches a lane.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| `Applicability/land.json`            | Audited declarative post-run applicability profile (`land.test.applicability.v1`) for the upstream Node suite: classifies only named failing tests as `not_applicable` with evidence; passes and unknown failures are untouched.                                                                                                                                                                                                                                                                                                                                                                                                                            |
| `ElectronOracle.mjs`                 | Opt-in (`LAND_ELECTRON_ORACLE=1`) upstream Electron unit-test oracle: stages the pinned upstream Electron runner from git blobs, runs it against Land's compiled `out`, and diffs its report with the shared harness report. Writes only under `<repo>/Target/ElectronOracle/`.                                                                                                                                                                                                                                                                                                                                                                             |
| `ElectronOracle/selftest.mjs`        | Self-tests for the oracle (`LAND_ELECTRON_ORACLE=1 node Element/Rest/Test/Upstream/ElectronOracle/selftest.mjs`); Node built-ins and temp fixtures only.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| `ServerSmoke.mjs`                    | HTTP/WebSocket smoke for a packaged Node/Browser/Headless server artifact (`--package <app dir>`): starts `node.exe serve.js` with `Smoke=1` (authored `serve.js` appends `--enable-smoke-test-driver`), checks packaged-server readiness (`out/server-main.js`, `workbench.html`, `bin/<serverApplicationName>.cmd`), health/shell/static/builtin extension assets and the smoke-test-driver configuration; headless mode checks the listening port, WebSocket upgrade and extension-host log instead of the workbench. Kills the server and confirms the port is closed.                                                                                  |
| `ServeEntry.test.mjs`                | Authored unit checks for `Artifact/Server/Serve.ts` (smoke-test-driver env/argument resolution, upstream `playwrightBrowser.ts` argument pass-through, `_VSCODE_FILE_ROOT` ordering) and the `Bin/` launchers (`node --test`).                                                                                                                                                                                                                                                                                                                                                                                                                              |
| `../../Configuration/Source/Test/**` | The staging implementation itself: `Gate/{Enabled,Roots,Exclude}.rs` + `Stage/{Run,Compile,Classify,Rewrite,Harness,Manifest,Runtime,Layer}.rs` + Rust tests.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |

Rest's own Rust tests remain in `Element/Rest/Test/*.rs` with their `[[test]]`
targets in `Element/Rest/Cargo.toml` (run with `cargo test -p Rest`).

## Gates - everything default-off

- **Compile time:** `TestStage` Cargo feature on `Rest` (and `Maintain` for the
  build axis). Default binaries contain no test stage and refuse an ambient
  `LandTestMode=1` with the rebuild instruction.
- **Build time:** `LandTestMode=1` (unset/0 skips discovery, compilation,
  harness staging, fixture/runtime staging and manifest writing). Release /
  production profiles are refused. `LandTestRoots` defaults to
  `vs/base/test/common`; `all`/`unit` select the full unit suite.
- **Run time:** these scripts only run when invoked explicitly. No package
  lifecycle hook, default build or product script calls them.
- **Electron oracle:** `LAND_ELECTRON_ORACLE=1` (truthy) gates every oracle
  subcommand; `install` is the only command that downloads dependencies and it
  is never automatic.
- **Packaging:** packaging is owned by `Build::Package`
  (`Maintain Build Package Stage|Verify|Probe|Ledger`;
  `Maintain Build --Package` stages after the build). The typed package owner
  does not yet derive test-build evidence (`buildKind=test`, `Test_Metadata`);
  product packages record `buildKind=product` and `test: null`, and packaging
  does not refuse a tree containing `vs/land-test`.

## Build the test tree (only when builds are allowed)

```powershell
# Explicit opt-in; debug profiles only. Writes Target/ and Element/Rest/Target/.
pwsh -NoProfile -File Element/Rest/Test/Upstream/Build.ps1 -Roots all
# or from the Rest package:
pnpm --dir Element/Rest run Test:Build -- -Roots all

# Preview without running anything:
pwsh -NoProfile -File Element/Rest/Test/Upstream/Build.ps1 -DryRun
```

`Build.ps1` runs:

1. `cargo build -p Rest --features TestStage`
2. `cargo build -p Maintain --features TestStage`
3. `Target\debug\Maintain.exe Build --Profile debug-bundled -- --features DebugREPL,RouteWindow,RouteIPC,RouteCocoon,DevLog --no-bundle`
   with `LandTestMode=1` and `LandTestRoots` set for that child process only.

For Rest-kind server profiles (`debug-server-node`, `web-browser`,
`debug-headless`) Maintain adds `TestStage` to the Rest build itself; the staged
tree lands in the profile's own Rest tree. Rest also accepts direct staging with
`Target\debug\Rest.exe Server` from `Element/Rest` with `LandTestMode=1` (no
separate `Rest Test` verb).

## Run the staged suite

```powershell
# Node lane (real Mocha TDD, default). Uses the newest SideCar Node >= 24.
node Element/Rest/Test/Upstream/Run.mjs --variant Full
# same through package scripts:
pnpm Test:Upstream:Node -- --out Element/Rest/Target/Microsoft/VSCode/out/vs --variant Full
pnpm --dir Element/Rest run Test:Upstream:Node -- --variant Full

# Parallel shards / focused runs are shared-runner options, forwarded verbatim:
node Element/Rest/Test/Upstream/Run.mjs --variant Full --jobs 4
node Element/Rest/Test/Upstream/Run.mjs --module vs/base/test/common/strings.test --grep strings

# Browser lane: headless installed browser, or a live Mountain DebugREPL.
node Element/Rest/Test/Upstream/Run.mjs --lane browser --variant Full
$env:LAND_TEST_BROWSER_MODE = 'tauri'; $env:LAND_REPL_PORT = '5052'
node Element/Rest/Test/Upstream/Run.mjs --lane browser --variant Full

# Electron oracle (separately gated).
$env:LAND_ELECTRON_ORACLE = '1'
node Element/Rest/Test/Upstream/ElectronOracle.mjs check --land-out Element/Rest/Target/Microsoft/VSCode/out
node Element/Rest/Test/Upstream/ElectronOracle/selftest.mjs

# Packaged server smoke (after a Node/Browser server package exists).
node Element/Rest/Test/Upstream/ServerSmoke.mjs --package <package-app-dir> --mode auto

# Shared harness self-tests (not Rest-specific; no staged tree needed).
node --test Script/Test/test
```

All shared-runner options (`--lane`, `--out`, `--variant`, `--module`, `--grep`,
`--json`, `--timeout`, `--reporter`, `--include-tests`, `--jobs`, `--shard`,
`--node`, `--applicability-profile`, `--no-applicability`, `--help`) are
accepted; an explicit `--out` or `--applicability-profile` overrides the Rest
defaults. See `Script/Test/README.md` for the shared manifest/report contracts.

## Run the staged extension-host suites

The eight upstream extension-host suites (`vscode-api-tests` singlefolder and
workspace, `typescript-language-features`, `markdown-language-features`,
`emmet`, `git`, `ipynb`, `configuration-editing`) are staged only with the
`TestStage` feature plus `LandTestMode=1`. The staged manifest
(`extensions.suites`) carries each suite's derived launch contract: the exact
`Mountain Open` argv with paths relative to the staging root (`<staged>` = the
directory that owns `out/` and `extensions/`), the `--EnableProposedAPI` grants,
the `workspaceKind` (`folder` / `workspace` / `temporary`) and the upstream
served-workbench `payload` pairs. Execution stays in the stock workbench: the
packaged Tauri app launches with the row's flags (`--extensionDevelopmentPath`,
`--ExtensionTestsPath`, the workspace folder or `.code-workspace` file and the
proposed-API grants), the workbench calls `_handleExtensionTests` ->
`$extensionTestsExecute` on the extension host and exits through
`nativeHost:exit` with the test runner's exit code.

```powershell
# Canonical owner: Maintain Test --Scenario runs the staged suites through the
# manifest launch rows (one packaged app launch per suite, temporary workspace
# and a run-scoped --user-data-dir supplied by the runner).
Target\debug\Maintain.exe Test --Scenario conformance-extension-suites `
  --Scenario-Argument package_directory=<package dir> `
  --Scenario-Argument manifest=Element\Rest\Target\Microsoft\VSCode\out\vs\land-test\manifest.json `
  --Output Target\tmp\land-test\conformance-extension-suites.json

# The same through the opt-in automation entry (explicit --package required):
node Element/Rest/Test/Upstream/Automate.mjs --conformance --package <package dir> `
  --conformance-scenario conformance-extension-suites

# Direct launch of one suite from its manifest row (debug build, no scenario):
Mountain.exe Open --extensionDevelopmentPath <staged>\extensions\git `
  --ExtensionTestsPath <staged>\extensions\git\out\test --Folder <empty workspace>
```

Limits: the manifest, the delivered CLI flags and the extension host cover the
Tauri desktop variants; the web/server variants' served-workbench `payload`
pairs are emitted but those routes have no wired extension host/renderer sink
yet, so they are recorded as a follow-up rather than a silent no-op.

## Packaged extension conformance

`--conformance` runs packaged conformance scenarios through the one
`Maintain Test --Scenario` owner and records the per-scenario exit code and
report verdict. By default it runs `conformance-extension-roundtrip` and
`conformance-extension-host-log`; add
`--conformance-scenario conformance-extension-suites --conformance-scenario <id>`
for the staged extension suites or any other built-in scenario. The packaged app
is launched only by the scenario owner, never by this automation entry.

## One-command automation (explicit opt-in)

`Automate.mjs` is the single reproducible entry point. It never builds Rust,
never installs Electron unless `--install-electron-oracle` is passed, never
launches Mountain/Tauri, and refuses `--prepare` while another `Rest`/`Maintain`
process is running. Select stages explicitly (at least one):

```powershell
# Plan only: prerequisite checks + exact commands, nothing spawned (exit 0).
node Element/Rest/Test/Upstream/Automate.mjs --all --dry-run

# Everything, with the packaged server artifact for --server-smoke.
node Element/Rest/Test/Upstream/Automate.mjs --all --variant Full --jobs 4 `
  --package <app dir containing node.exe and serve.js>

# Against a tree already staged by upstream-test-runner (no second staging,
# no duplicate Node run): Electron oracle check/stage/run/diff using that
# Node-lane report, then the standalone browser lane.
node Element/Rest/Test/Upstream/Automate.mjs --electron-oracle --browser `
  --land-report <upstream-test-runner node report.json>

# Stage + Node lane only (first run owner: upstream-test-runner).
node Element/Rest/Test/Upstream/Automate.mjs --node --variant Full --jobs 4 `
  --report-directory Target/tmp/land-test/reports/node-lane
```

Outputs under `<repo>/Target/tmp/land-test/automation/<UTC timestamp>/` (or
`--report-directory <dir>`): `summary.json` (`land.test.automation.v1`),
`summary.md`, `reports/` (copies of lane/oracle/diff/smoke reports) and `logs/`
(stdout/stderr of every spawned program, including exact command lines). Exit
codes: `0` all requested stages passed (or dry-run plan), `1` a stage failed,
`3` a requested stage was blocked and none failed, `2` usage error.

Failure classification in `summary.json`: `passed`; `land-regression` (staging
failed, module failed to load or lacked compiled output, server smoke failed, or
the Electron oracle diff reports `land-divergence`); `upstream-baseline` (oracle
diff reports `shared-candidate`, `divergent-failure` or `oracle-only`; candidate
only, since both arms consume the same Land-compiled JS and no pristine upstream
baseline is run); `blocked` (unmet prerequisite or stage timeout);
`indeterminate` (failing Node/browser tests not yet attributed, or a runner
crash without a report). A failing Node stage in the same run is refined from
the Electron oracle diff when both stages ran.

## Reuse / no duplication

- One execution engine: `Script/Test/lib/**` + `Script/Test/run.mjs` (Mocha Node
  lane, CDP browser lane, Electron lane seam, report/applicability modules).
  Rest owns only the defaults and the upstream-specific contracts.
- One staging implementation: `Configuration/Source/Test/**` compiles tests at
  build time with the product compiler, carries fixtures, stages the Sky harness
  (`Element/Sky/Source/Workbench/TestHarness`) and test-only runtime packages,
  and writes the manifest the shared runner consumes.
- One harness asset tree: Sky's `TestHarness` (copied into `vs/land-test` by
  Rest's `Stage::Harness` only when test mode is on).
- One applicability profile: `Applicability/land.json` (consumed by the shared
  overlay engine in `Script/Test/lib/applicability.mjs`).
