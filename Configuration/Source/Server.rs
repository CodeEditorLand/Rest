//! # Server: compile the VS Code server tree, then place what it runs with
//!
//! ## Contract
//!
//! - `Product() -> crate::Flavor::RestFlavor`: reads the `Product` environment gate
//!   and parses it as a `Flavor`.
//! - `Fn() -> anyhow::Result<()>`: recovers/clears staging, compiles the
//!   dependency `src` tree into `out/`, then runs carry, transform, generate,
//!   place, manifest and extension phases in order and swaps the staged tree
//!   into the final target.
//! - `MUST` refuse a failed compile before any placement (mechanism: `?` on
//!   `Compiler::Lifecycle::Run::Fn::Fn`).
//! - `MUST` write every phase to the staging root and touch the final target
//!   only at the swap (mechanism: `Layout::RestLayoutRow { Target: StagingRoot, .. }`
//!   and `Staging::Swap::Fn`).
//! - Refuses an I/O or phase error as `Err` (mechanism: `anyhow::Result`).
//! - The file-level passes write their one-file modules into the staged tree:
//!   `Rewrite::Shapes::Payload::Apply::Files::Fn` (stylesheet payloads and the
//!   webview shell), `Expose::Accessor::Files::Fn`
//!   (`vs/workbench/browser/CELExposeAccessor.js`, the module
//!   `Expose::Patch::Fn::Fn` imports), and the `Substitute::Install` (the
//!   telemetry, update and extension-gallery providers), the
//!   `Builtin`/`Static`/`Search`/`Telemetry`/`Asset` passes; each is marker- or
//!   content-guarded and skipped by `Disable`. `Static` teaches the compiled
//!   Node web client server to serve the origin-root `/Static/*` layout
//!   (`/Static/Application/vs/*` from `out/vs/*`, the manifest and extension
//!   trees from the Rest root) that Rest's worker/iframe rewrites and builtin
//!   scanner already request.
//! - `MUST` generate the Agent Host browser credential bundle into
//!   `<Target>/<Out>/vs/platform/agentHost/browser/agentHostCryptoModule.js`
//!   from upstream's `build/next/agentHostCryptoEntry.ts` during the generated
//!   phase (`Server::Run::Fn` calls `Server::Generated::Agent_Host_Crypto::Fn`
//!   right after `Server::Generated::Fn`), after the runtime packages are
//!   placed so Rolldown resolves `libsodium-wrappers` and `@hpke/core` from the
//!   tree's own `node_modules`; a missing entry or bundle fails the build.
//! - `MUST` omit the `vsda` package from the placed runtime dependencies and
//!   print `vsda\tomitted` naming the consequence (mechanism: the package
//!   filter and the `Vsda_Omitted` note). `vsda` is VS Code's signing module;
//!   the workspace copy is a stub with no `validator`/`signer` exports, and the
//!   server calls `new vsda.validator()` on every WebSocket upgrade when the
//!   directory exists, which throws and drops the connection. With the
//!   directory absent the server sets `_vsdaMod = null` and accepts the
//!   unsigned handshake.
//! - `MUST NOT` stage upstream tests in a default build: the test stage is
//!   compiled only with the off-by-default `TestStage` Cargo feature, and even
//!   then only when `LandTestMode` is truthy (`1`, `on`, `true`, `yes`). Only
//!   under both does `Fn` call `Test::Stage::Run::Fn(&Paths, &Profile.Config)`
//!   after every product phase and before `Staging::Swap::Fn`, adding the
//!   selected upstream test roots and the `vs/land-test` harness/manifest to
//!   the staged tree (mechanism: the module and the single call site are
//!   `#[cfg(feature = "TestStage")]`, and the call is inside `if TestMode`).
//!   With the feature or the gate off the staged tree is the product tree, byte
//!   for byte.
//! - Declares two category routers and re-exports each so `Server::<Child>`
//!   keeps naming every module directly: `Build` (`Run`, `Staging`, `Carry`,
//!   `File`, `Map` and `Polyfill`) and `Tree` (`Gate`, `Dependency`,
//!   `Generated`, `Product` and `Stylesheet`).
//!
//! ## Limits
//!
//! - Reads the `Product`, `ProductFlavor`, `Clean`, `Disable`, `SourceMaps` and
//!   `LandTestMode` environment flags; a caller cannot supply the layout as a
//!   value yet.
//! - Producer records are written only when `../../Target/Knowledge.redb`
//!   exists; a failed record prints and does not fail the build.
//! - Does not roll back a failed phase; the final target is untouched until
//!   `Staging::Swap::Fn`.
//! - Does not sign the WebSocket handshake: no real `vsda` signing module is
//!   available in this workspace, so the served tree deliberately performs the
//!   unsigned handshake. Replacing the workspace stub with a real `vsda`
//!   package and relaxing this omission filter to place it is the path to a
//!   signed handshake; `Rest` cannot verify or mint signatures itself.
//!
//! Implementation detail: `Exclude` is the compile exclusion list used only by
//! `Fn`.
//!
//! Cohesive mechanism: `Fn` owns the ordered phase sequence and the `Product`
//! gate shared with `Product`.
//!
//! Because: the layout, gates and phase order are one mutation's facts, not
//! values spread across a shell script, JSON config and CLI flags.

pub mod Build;

pub mod Tree;

pub use Build::*;

pub use Tree::*;
