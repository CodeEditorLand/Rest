//! # Expose: hand the workbench's services to the shell
//!
//! ## Contract
//!
//! - `Patch::Outcome::PatchOutcomeEnum`: `Rewritten(String)` when a module was
//!   patched, `Unchanged` when it was already injected, unanchored or
//!   unparseable.
//! - `Patch::Marker::Const`: the text marker the injection adds
//!   (`CELExposeAccessor`), used to detect a module already patched.
//! - `Patch::Owns::Fn(<Path>) -> bool`: whether the path is one of the three
//!   workbench-creating modules (`vs/workbench/browser/web.main.js`,
//!   `vs/workbench/browser/web.factory.js`,
//!   `vs/workbench/electron-browser/desktop.main.js`); the
//!   `vs/sessions/browser` copies are NOT owned.
//! - `Patch::Fn::Fn(<Text>, <Path>) -> Patch::Outcome::PatchOutcomeEnum`:
//!   patches one of the three workbench-creating modules by inserting the
//!   accessor import and call after the anchor nodes. `web.main.js` and
//!   `desktop.main.js` import and call `ExposeAccessor(instantiationService)`;
//!   `web.factory.js` imports and calls `OnWorkbenchReady(workbench)`.
//! - `Accessor::Files::Fn(<Root>, <Skip>) ->
//!   Accessor::Report::AccessorReportRow`: writes the compiled
//!   `CELExposeAccessor` module
//!   (`Rewrite::Shapes::Payload::Live::Accessor_Text::Fn`) to
//!   `<Root>/vs/workbench/browser/CELExposeAccessor.js`, rewriting it when the
//!   compiled text changed; `Skip` returns
//!   `Accessor::Report::AccessorReportRow::default()`.
//! - `MUST NOT` patch twice: a text containing `Patch::Marker::Const` is
//!   `Unchanged` (mechanism: `Text.contains`).
//! - `MUST NOT` guess an anchor: a module without the expected import or
//!   startup/complete node is returned `Unchanged` (mechanism:
//!   `Option`/`match`).
//! - `MUST` insert edits back to front so earlier offsets stay valid
//!   (mechanism: descending sort).
//!
//! ## Limits
//!
//! - Paths outside the three owned modules, and texts that fail to parse, are
//!   returned `Unchanged` without diagnostics.
//! - Anchors are AST nodes: an import of `/nls.js` or `../../nls.js` for
//!   desktop, an import ending `performance.js` for web, a declarator named
//!   `instantiationService` initialised by a `startup()` call, and a call to
//!   `complete` with a `workbench` argument; a renamed anchor is not followed.
//! - The injected import binds `ExposeAccessor as __CEL_ExposeAccessor` on
//!   every branch and additionally `OnWorkbenchReady as __CEL_OnWorkbenchReady`
//!   on `web.factory.js`; both exports come from the sibling
//!   `CELExposeAccessor.js` written by `Accessor::Files`.
//!
//! Because: stock VS Code keeps the instantiation service inside
//! `BrowserMain.open()` and completes `workbenchPromise` with the `IWorkbench`
//! facade, so the compiled modules are patched narrowly and idempotently.

/// Patch one workbench-creating module with the accessor import and call.
pub mod Patch;

/// Write the compiled `CELExposeAccessor` module into the workbench tree.
pub mod Accessor;
