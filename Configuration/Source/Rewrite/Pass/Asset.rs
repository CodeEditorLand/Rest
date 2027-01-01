//! # Rewrite::Pass::Asset: extension asset URIs served from the https dev origin
//!
//! ## Contract
//!
//! - `Files(Root, Skip) -> Report`: rewrites the one owned module
//!   `vs/base/common/network.js` under `Root` so `FileAccessImpl.uriToBrowserUri`
//!   returns the page origin's `http(s)://` URL for a built-in extension asset
//!   under the Rest builtin-extensions tree, the virtual `/Static/extensions/`
//!   mount, or (on HTTPS pages) the user extensions root (`/Local/extensions/`).
//!   WebKit blocks `vscode-file://` subresources as mixed content on HTTPS, and
//!   Chromium/WebView2 blocks custom-scheme fonts as non-CORS requests on both
//!   HTTP and HTTPS; serving the mounted extension roots from the page origin
//!   avoids both failures.
//! - `MUST` be marker-guarded (`/* LAND_ASSET_ORIGIN */`) and idempotent: a
//!   module that already carries the marker, or does not carry the compiled
//!   `vscode-file` conversion anchor, is reported `Unchanged`.
//! - Refuses a missing module or a skip by returning `Report::default()`; a
//!   failed write is recorded in `Report.Refused` instead of being swallowed.
//! - Declares the `Asset` categories `Matching` (report, marker, original and
//!   tree), `Mounts` (mount, user, user mount and files); each category router
//!   declares its children from `Asset/<Child>.rs`.
//! - Public re-export contract: `pub use Matching::*;`, `pub use Mounts::*;`
//!   preserve every old path `Asset::<Child>`.
//! - `Tests` remains a private `cfg(test)` root child and is not re-exported.
//!
//! ## Limits
//!
//! - Maps only the mounted extension roots (`Static/extensions` on HTTP/HTTPS
//!   pages, and `Local/extensions` on HTTPS dev pages); any other `file:` URI
//!   keeps its `vscode-file://` conversion.
//! - The Tauri localhost plugin serves `Static/extensions` from the embedded
//!   frontend; user extensions under `/Local/extensions` remain on the dev
//!   server mount.

pub mod Matching;

pub mod Mounts;

#[cfg(test)]
#[path = "Asset/Tests/Tests.rs"]
mod Tests;

pub use Matching::*;

pub use Mounts::*;
