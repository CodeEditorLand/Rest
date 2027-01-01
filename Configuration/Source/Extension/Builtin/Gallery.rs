//! # Extension::Builtin::Gallery: the configured gallery and download URLs
//!
//! ## Contract
//!
//! - `Configured::Fn(&Path) -> Option<String>`: resolves the gallery
//!   `serviceUrl` from `LandBuiltinExtensionGallery`, the staged product
//!   document, or the authored runtime product document
//!   (`Element/Sky/Public/product.json`).
//! - `URL::Fn(&str, &Pin::BuiltinPin) -> Option<String>`: builds the exact-version
//!   VSIX URL for an Open VSX native API service URL (`.../api`) or a
//!   marketplace-style gallery service URL (`.../gallery`), matching the two
//!   URL shapes Land and upstream VS Code configure.
//! - `MUST` return `None` rather than guess when the service URL or pin name is
//!   empty or malformed (mechanism: `split_once` and empty checks).
//!
//! ## Limits
//!
//! - URL construction only: it does not request metadata or follow redirects;
//!   `Fn::Stage_With` performs the HTTP request and checksum verification.
//! - Open VSX's native `files.download` metadata is not queried because its
//!   exact-version path is deterministic from the pin.

/// Resolve the configured gallery service URL.
pub mod Configured;

/// Build one exact-version VSIX download URL.
pub mod URL;
