//! # CLI::Run::Build::Watch::Reload::HTTP::MIME: content type by extension
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> &'static str`: the content type for a file extension,
//!   defaulting to `application/octet-stream`.
//! - The extension table is `Hosted::MIME::FromPath`; Rest owns only the
//!   octet-stream fallback for the reload HTTP server.
//!
//! ## Limits
//!
//! - The extension is matched lowercase by the shared table; unknown extensions
//!   are binary.

/// Content type by file extension.
pub(super) fn Fn(Path: &Path) -> &'static str {
	Hosted::MIME::FromPath::Fn(Path).unwrap_or("application/octet-stream")
}

use std::path::Path;
