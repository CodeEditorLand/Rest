//! # Extension::Builtin::Gallery::URL: exact-version VSIX download URL
//!
//! ## Contract
//!
//! - `Fn(&str, &Pin::BuiltinPin) -> Option<String>`: splits `name` at its first dot
//!   into publisher and extension name; a service URL ending in `/api` answers
//!   the Open VSX native file URL, any other non-empty service URL answers the
//!   marketplace `/publishers/<publisher>/vsextensions/<name>/
//!   <version>/vspackage` URL.
//!
//! ## Limits
//!
//! - Does not encode URL segments; pins come from the trusted product document
//!   and are already restricted to safe segments by `Pin::Fn`.

/// Build the exact-version VSIX download URL for `Pin` on `ServiceURL`.
pub fn Fn(ServiceURL:&str, Pin:&Pin::BuiltinPin) -> Option<String> {

	let ServiceURL = ServiceURL.trim().trim_end_matches('/');

	if ServiceURL.is_empty() {
		return None;
	}

	let (Publisher, Name) = Pin.Name.split_once('.')?;

	if Publisher.is_empty() || Name.is_empty() {
		return None;
	}

	if ServiceURL.ends_with("/api") {
		return Some(format!(
			"{ServiceURL}/{Publisher}/{Name}/{Version}/file/{Publisher}.{Name}-{Version}.vsix",

			Version = Pin.Version
		));
	}

	Some(format!(
		"{ServiceURL}/publishers/{Publisher}/vsextensions/{Name}/{Version}/vspackage",

		Version = Pin.Version
	))
}

use super::super::Pin;
