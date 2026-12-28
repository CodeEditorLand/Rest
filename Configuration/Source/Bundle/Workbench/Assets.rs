//! # Bundle::Workbench::Assets: additive runtime assets copied into the bundle
//!
//! ## Contract
//!
//! - `Kind`: classifies one compiled-tree-relative path as a copyable runtime
//!   asset (`css`, `worker`, `wasm`, `nls`, `product`) or `None`.
//! - `Copy`: copies every selected asset from the compiled tree into the
//!   staging directory, preserving its relative path, never overwriting a file
//!   the bundler already emitted, and returns the sorted `Asset` rows.
//!
//! ## Limits
//!
//! - It copies only runtime assets, not the whole compiled tree: stylesheets,
//!   worker entry modules, wasm, the NLS scripts/data, `product.json`, the
//!   workbench product icons and the generated Agent Host browser credential
//!   bundle (`agentHostCryptoModule.js`).
//! - Built-in extensions are not copied: they live in the sibling `extensions/`
//!   directory (about 258 MB in this tree) and are already served from the
//!   `/Static/extensions/` mount by `Rewrite::Pass::Asset`; copying them would
//!   duplicate the tree without changing any URL the runtime uses.
//! - The runtime URL contract is unchanged: `runtime.vscodeFileRoot` still
//!   names the bundle mount (so stylesheets copied here resolve through
//!   `FileAccess`), while `runtime.nls`, `runtime.product` and
//!   `runtime.workerBase` keep naming the compiled tree under
//!   `/Static/Application/`. The copies are additive mirrors declared in
//!   `assets` and `files`. Worker and extension-host iframe descriptors are
//!   rewritten by `Rewrite::Resource::Worker` to `/Static/Application/` URLs,
//!   so the raw worker copies here are never the module graph a bundled
//!   workbench loads.

pub mod Copy;

pub mod Kind;

#[cfg(test)]
mod Tests;
