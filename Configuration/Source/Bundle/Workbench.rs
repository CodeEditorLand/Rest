//! # Bundle::Workbench: the Rolldown workbench bundle producer
//!
//! ## Contract
//!
//! - `Fn(Request, Out) -> Result<Manifest>`: validates a
//!   `land.rest.bundle.request.v1`, resolves the compiled tree, selects the
//!   variant's working boot entry, optionally rewrites the computed workbench
//!   import of the Electron and Sessions boots, bundles with Rolldown as ESM
//!   for the browser, writes the bundle into a sibling staging directory, and
//!   atomically publishes it as `<Out>` with `manifest.json` last.
//! - `MUST` map `electron` to
//!   `vs/code/electron-browser/workbench/workbench.js`, `browser` and
//!   `workbench` to `vs/code/browser/workbench/workbench.js`, and `sessions` to
//!   `vs/sessions/electron-browser/sessions.js` (mechanism: `Entry_Of`).
//! - `MUST` rewrite `await import(workbenchUrl)` to a literal relative import
//!   for the Electron and Sessions boots so Rolldown follows the workbench main
//!   (mechanism: `Prepare_Entry`).
//! - `MUST` emit `runtime.vscodeFileRoot` as the normalised request `baseUrl`
//!   (the bundle mount under `/RestBundle/<variant>/`) and copy nothing from
//!   the compiled tree; the manifest only declares files the bundle produced
//!   (mechanism: `Runtime` and `Collect_Files`).
//! - Refuses an unknown schema, variant, mode, logical entry, non-empty
//!   externals, a missing compiled tree or entry, and a missing entry chunk as
//!   `Err`.
//!
//! ## Limits
//!
//! - It bundles only the entry's Rolldown graph; runtime assets that are
//!   resolved by `FileAccess` or `importAMDNodeModule` (CSS, workers, wasm,
//!   NLS, product, extensions) remain in the compiled tree at
//!   `/Static/Application/` and are not copied into the bundle. The explicit
//!   `nls`, `product` and `workerBase` URLs keep naming that tree while
//!   `vscodeFileRoot` names the bundle mount.
//! - The transformed Electron and Sessions entries are temporary siblings of
//!   the compiled entry and are removed after the bundle attempt.

pub mod Entries;

pub mod Entry;

pub mod Fn;

pub mod Input;

pub mod Publish;
