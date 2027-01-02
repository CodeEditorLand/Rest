//! # Rewrite::Shapes::Payload: the shell-reality payloads Rest prepends to the workbench
//!
//! ## Contract
//!
//! - `Entry`: one payload - its name, the module suffixes it targets, its
//!   build-time marker, the compiled program it prepends, and whether it is a
//!   UI/rendering payload (`UI`, skipped under `DisableUIFixes`).
//! - `TitlebarIcon` links the real theme-aware stylesheet
//!   `vs/workbench/browser/media/titlebar-application-icon.css` (emitted by
//!   `Rewrite::Pass::Icon` from `Rewrite/Program/Icon/TitlebarIcon.css`) that
//!   switches between the dark-theme (white plate) and light-theme (black
//!   plate) Land titlebar SVGs under the `.monaco-workbench.vs-dark`/`.vs`/
//!   `.hc-black`/`.hc-light` theme classes; the payload assembles no CSS
//!   strings at runtime.
//! - `Entries() -> Vec<Entry>`: the declared order the payloads prepend in,
//!   with each program read from the live payload directory (`RestPayloadDir`,
//!   set by `Rest Watch` and by `Server::Polyfill` for the tree build) when
//!   that file exists, else the embedded string. Entry payloads target every
//!   workbench entry (`vs/code/browser/workbench/workbench.js`,
//!   `vs/code/electron-browser/workbench/workbench.js` and
//!   `vs/sessions/electron-browser/sessions.js`, the Sessions bundle variant's
//!   boot entry). The last four are the shell polyfill bundles
//!   (`Polyfill/Telemetry`, `Process`, `FileProtocol`, `IPCRenderer`) bundled
//!   by `Server::Polyfill` from `Rewrite/Polyfill/*.ts` at tree-build time (not
//!   embedded; a missing payload dir leaves them empty); they are wire-level
//!   (`UI` false) and skipped only by `Disable`.
//! - `PartZIndex` is currently disabled through
//!   `Policy::Schema::Rewrite::PayloadDisabled::Kind::Struct`: `Entries()` filters disabled names
//!   out before applying, so neither its program nor its `__LAND_PART_ZINDEX__`
//!   marker reaches generated workbench output. Its definition, compiled
//!   injector and `Program/Payload/PartZIndex.css` asset are preserved; remove
//!   the `PartZIndex` row from `Policy::Schema::Rewrite::PayloadDisabled::Containers::Fn()`
//!   to re-enable it.
//! - The lazy-paint, interactivity and macOS titlebar offset stylesheets are
//!   real `.css` assets under `Rewrite/Style/` (`DisableLazyPaint.css`,
//!   `WorkbenchInteractivity.css`, `MacTitlebarOffset.css`). `Files` emits them
//!   through `Apply::Assets` into
//!   `<Root>/vs/workbench/browser/media/land-*.css`, where `Server::Stylesheet`
//!   concatenates them into `workbench.css` and the payload programs link each
//!   emitted asset through a `<link rel="stylesheet">`; the payload programs
//!   assemble no CSS strings at runtime.
//! - `Accessor_Text() -> String`: the standalone `CELExposeAccessor` module
//!   (embedded from `Payload/CELExposeAccessor.ts`, live when the watch
//!   compiled it), written to the tree by `Expose::Files` rather than prepended
//!   to a workbench entry.
//! - `Apply(Module, Text, Skip, SkipUI) -> Option<Effect>`:
//!   - `None` when `Skip` is set (the master `Disable` gate: vanilla tree) or
//!     no entry names `<Module>`;
//!   - for each matching entry in declared order: a `UI` entry is skipped when
//!     `SkipUI` is set; an entry whose marker is already in `<Text>` is left
//!     alone; otherwise `\n/* <Marker> */\n<Program>\n` is prepended in
//!     declared order;
//!   - `Effect::Rewritten` when at least one entry was prepended,
//!     `Effect::Satisfied` when every matching entry's marker was already
//!     present.
//! - `Files(Root, Skip, SkipUI) -> Report`: walks `<Root>` for the stylesheet
//!   payloads and appends each matching sheet once (marker guarded):
//!   `editor/browser/**/*.css` gets the editor GPU-layer sheet,
//!   `workbench/contrib/terminal/browser/media/*.css` gets the terminal
//!   GPU-layer sheet. It also emits the standalone payload stylesheets into
//!   `<Root>/vs/workbench/browser/media/` through `Apply::Assets` (the two UI
//!   sheets are skipped under `SkipUI`, the macOS titlebar offset sheet is not)
//!   and applies the webview shell patches to the owned `pre/index.html`; a
//!   `Webview::Effect::Refused` reason is recorded in `Report.Refused` (with
//!   the file) rather than counted `Unchanged`, and a failed write is recorded
//!   in `Report.Refused` instead of being swallowed.
//! - `MUST NOT` prepend a program twice: the marker comment is the evidence
//!   (mechanism: `Text.contains`).
//!
//! ## Limits
//!
//! - `Apply` matches modules by suffix only; it does not verify the module's
//!   directory.
//! - `Files` does not parse CSS: it appends the declared sheet verbatim and
//!   checks the marker as text.
//! - The payload programs run at module evaluation; a failure inside one is
//!   swallowed by the program itself, not by this module.
//!
//! Because: these are WKWebView/Tauri shell-reality behaviours (polyfills,
//! compositor hints, titlebar geometry, eager boot, telemetry off) that belong
//! to the product tree, not to a Sky page or a Mountain init script - the
//! Server route serves the Rest tree directly and never loads Sky.

pub mod Contract;

pub mod Entry;

pub mod Phase;

pub mod Table;

pub mod Live;

pub mod Apply;

pub mod Macro;

#[cfg(test)]
#[path = "Payload/Tests/Tests.rs"]
mod Tests;
