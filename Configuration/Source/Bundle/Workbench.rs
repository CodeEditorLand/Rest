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
//!   `vs/sessions/electron-browser/sessions.js` (mechanism:
//!   `Variant::Entry_Of`).
//! - `Variant::BundleVariantSchema` + `Instance<BundleVariantSchema>` project
//!   each variant to boot entry row from `Bundle::Manifest::Schema::Variants`
//!   and `Common::Bundle::Workbench::Entries`; no second variant list.
//! - `MUST` rewrite `await import(workbenchUrl)` to a literal relative import
//!   for the Electron and Sessions boots so Rolldown follows the workbench main
//!   (mechanism: `Prepare_Entry`).
//! - `MUST` emit `runtime.vscodeFileRoot` as the normalised request `baseURL`
//!   (the bundle mount under `/RestBundle/<variant>/`) (mechanism: `Runtime`).
//! - `MUST` mirror the compiled tree's runtime assets (CSS, worker entries,
//!   wasm, NLS scripts/data and `product.json`) into the bundle without
//!   overwriting an emitted chunk, declare them additively in `assets` and
//!   `files`, and leave the `nls`, `product` and `workerBase` runtime URLs
//!   naming the compiled tree (mechanism: `Assets::Copy` and `Collect_Files`).
//! - Refuses an unknown schema, variant, mode, logical entry, non-empty
//!   externals, a missing compiled tree or entry, and a missing entry chunk as
//!   `Err`.
//!
//! ## Limits
//!
//! - It bundles the entry's Rolldown graph and mirrors selected runtime assets
//!   beside it. Stylesheets resolve through `FileAccess` against
//!   `vscodeFileRoot` (the bundle mount) and are served from the copy; the
//!   explicit `nls`, `product` and `workerBase` URLs keep naming the compiled
//!   tree at `/Static/Application/`, so their copies are additive mirrors.
//!   Built-in extensions stay in the sibling `extensions/` tree, already served
//!   from `/Static/extensions/`; copying their 258 MB would not change any URL
//!   the runtime uses.
//! - The transformed Electron and Sessions entries are temporary siblings of
//!   the compiled entry and are removed after the bundle attempt.

pub mod Assets;

pub mod Entry;

pub mod Fn;

pub mod Input;

pub mod Publish;

pub mod Variant;
