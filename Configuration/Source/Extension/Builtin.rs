//! # Extension::Builtin: stage the marketplace built-ins `product.json` pins
//!
//! ## Contract
//!
//! - `Fn(&Layout::RestLayoutRow) -> Result<()>`: reads `builtInExtensions` from
//!   the pinned upstream `product.json`, resolves each pin from a verified
//!   local cache archive or the configured gallery, verifies the archive
//!   SHA-256 against the pin, extracts `extension/**` into the staged
//!   extensions root and injects the pin's `metadata` as `__metadata` in
//!   `package.json`.
//! - `Stage_With(&Request) -> Result<Outcome>`: the same staging over explicit
//!   pins, gallery, cache directories and mode, so tests never need the network
//!   or the repository tree.
//! - `MUST` verify the whole archive's SHA-256 before extracting or caching it
//!   (mechanism: `Verify::Fn` over the downloaded or cached bytes).
//! - `MUST` extract only entries under `extension/`, strip that prefix and
//!   refuse a path that escapes the destination (mechanism: `Extract::Fn`).
//! - `MUST` keep the default build usable offline: an unavailable archive is
//!   reported and skipped unless `LandBuiltinExtensionMode=require` asks for
//!   the strict build failure (mechanism: `Mode`).
//!
//! ## Limits
//!
//! - Only the `builtInExtensions` array is staged; `webBuiltInExtensions` is
//!   not present in the pinned product document and is not fetched.
//! - The archive is the marketplace VSIX; its bundled JavaScript is shipped
//!   as-is and is not compiled from upstream sources.
//! - The stage writes into `Paths.Target` (the staging root); the server swap
//!   publishes it together with the rest of the tree.

/// One pinned `builtInExtensions` entry from the product document.
pub mod Pin;

/// Gallery download URLs for one pin.
pub mod Gallery;

/// Cache archive names and lookup directories.
pub mod Cache;

/// SHA-256 verification of a VSIX archive against its pin.
pub mod Verify;

/// Safe extraction of a VSIX into one staged extension directory.
pub mod Extract;

/// Environment-selected staging mode.
pub mod Mode;

/// The staging operation and its testable request/outcome surface.
pub mod Fn;
