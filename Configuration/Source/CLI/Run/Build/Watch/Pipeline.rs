//! # CLI::Run::Build::Watch::Pipeline: the one action a changed file triggers
//!
//! ## Contract
//!
//! - `Kind`: the owner of a changed path - `Vscode(File)` (a pinned Editor
//!   TypeScript module), `Rewrite(File)` (a Rest rewrite program, polyfill or
//!   stylesheet), `Rest(File)` (a non-Rewrite Rest compiler source),
//!   `Package(Name)` (a turbo workspace package) or `Rust` (the Mountain Rust
//!   tree).
//! - `Classify(Land, Packages, Path) -> Option<Kind>`: maps a changed path to
//!   its owner (`Vscode` under `Dependency/Microsoft/Dependency/Editor/src`,
//!   `Rewrite` under `Element/Rest/Configuration/Source/Rewrite`, `Rust` under
//!   `Rest` for any other `.ts`/`.tsx`/`.mts`/`.cts`/`.jsx`/`.rs` under
//!   `Element/Rest/Configuration/Source` and for `Element/Rest/Cargo.toml` or
//!   `Element/Rest/Configuration/Build.rs`, `Rust` under `Element/Mountain`
//!   with the `Target`, `node_modules`, `Documentation`,
//!   `Configuration/Generated` (covering its `Water` and `Rest` trees) subtree
//!   ignored by slash-normalised path, else the workspace package whose turbo
//!   inputs contain it); `None` when nothing owns it.
//! - When `TauriDev` is set to a true value, Mountain Rust paths classify as
//!   `None`: Tauri's own dev watcher rebuilds and restarts the app, so Rest's
//!   live loop must not hold the Cargo build lock or race that rebuild.
//! - `Runner`: the live action set - `Land`, `Dev` (the live payload directory
//!   exported as `RestPayloadDir`) and the product policy
//!   (`Server::Product::Fn::Fn`, behind a lock so a stylesheet change can
//!   refresh its `Drag` selectors).
//! - `Runner::Apply(&self, Kind) -> Result<(), String>`:
//!   - `Vscode`: compiles the one file into the Rest tree
//!     (`Compiler::Lifecycle::Run::One::Fn` under the tree profile), then
//!     realises the module with the product policy and writes the realised
//!     bytes when they differ.
//!   - `Rewrite`: compiles the changed TS with OXC (`Transpile::Fn`) into the
//!     live payload directory (a `Polyfill/` helper re-bundles every polyfill
//!     entry through Rolldown with the Wind alias, `Program/` plain) or copies
//!     a changed stylesheet, then recompiles every module a rewrite family owns
//!     (`Owned_Modules`: both workbench entries, the program-set modules, icon,
//!     output-folder, terminal, webview element and worker caller modules) from
//!     source and realises them so the live payload/program is applied to a
//!     clean base (the markers would otherwise keep the old bytes). A changed
//!     stylesheet also re-extracts the drag/no-drag selectors from the tree
//!     (`Rewrite::Shapes::Drag::Extract::Fn` over `Out`, the root the tree
//!     build reads) into the product policy and, when the selectors changed,
//!     recompiles the `Drag` titlebar modules and re-runs the tree rewrites so
//!     the rendered selector lists follow the sheet instead of staying at their
//!     first-run values.
//!   - `Package`: runs turbo's `prepublishOnly` for `@codeeditorland/sky...`
//!     and the changed package (`--filter=<name>...`), which recompiles Sky and
//!     its dependencies. Passes `Increment` as the digest of the Rest tree
//!     (`Store::Runtime::Publish::Digest::Fn`) so `__INCREMENT__` - the service
//!     worker cache name - changes with the scripts and a new worker installs
//!     them.
//!   - `Rust`: runs `cargo build -p Mountain` so the debug binary is refreshed
//!     (a Tauri dev session restarts the app).
//!   - `Rest`: runs `cargo build -p Rest` so the compiler binary is refreshed;
//!     the running watcher keeps the old binary until it is restarted (and on
//!     Windows the link fails while that binary is running, which is reported
//!     and keeps the loop alive).
//! - `Apply_Tree_Rewrites(&self) -> Result<usize, String>`: runs the file-level
//!   rewrites (`Builtin`, `Search`, `Telemetry`, `ExtHostShim`, `Asset`), the
//!   payload pass (`Payload::Files`: stylesheet payloads and the
//!   `pre/index.html` webview shell), the accessor pass (`Expose::Files`:
//!   writes `vs/workbench/browser/CELExposeAccessor.js`) and the substitute
//!   pass (`Substitute::Install::Fn`: the telemetry, update and
//!   extension-gallery providers, the same call `Server::Run::Fn::Fn` makes)
//!   over the tree; returns how many files changed. Re-running it after a live
//!   compile restores the substitute modules a watched source edit overwrote.
//! - Refuses a failed compile or command as `Err(String)`; the caller reports
//!   it and keeps watching.
//!
//! ## Limits
//!
//! - `Vscode` compiles only the changed module; importers are served as
//!   compiled and resolve the new file at reload.
//! - `Package` relies on turbo's own input hashing; it passes no `--force`.
//! - `Rewrite` recompiles the modules the rewrite families declare; a program
//!   that owns a module outside that list needs it compiled from source by
//!   hand.
//! - A stylesheet change re-extracts the drag selectors from the compiled tree
//!   `Out`; the live `Dev/Style` sheet reaches that tree only through
//!   `Payload::Files`.
//! - A `Rest` rebuild refreshes the binary on disk but does not restart the
//!   running watcher, so the new compiler code takes effect on the next start.

pub mod Kind;

pub mod New;

pub mod Owner;

pub mod Prepare;

pub mod Query;

pub mod Run;

/// The live action set for one workspace.
pub struct Runner {
	/// The Land root.
	pub Land:PathBuf,

	/// The live payload directory (`RestPayloadDir`).
	pub Dev:PathBuf,

	/// The live-reload port.
	pub Port:u16,

	/// The product policy (`Defines`, `Drag`, `Disable`, `DisableUIFixes`),
	/// behind a lock so a stylesheet change can refresh `Drag`.
	pub Product:std::sync::RwLock<crate::Server::Product::Struct>,

	/// The Sky shell variant the turbo `prepublishOnly` env carries.
	pub Variant:Option<String>,
}

use std::path::PathBuf;
