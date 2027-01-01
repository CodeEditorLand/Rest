//! # Bundle::Workbench::Input::Normalise_Base: the public base URL
//!
//! ## Contract
//!
//! - `Fn(&str, &str) -> Result<String>`: the public base URL, defaulting to
//!   `/RestBundle/<variant>/`, starting and ending with `/`.
//! - Refuses a base that does not start with `/` (mechanism: `bail!`).
//!
//! ## Limits
//!
//! - It appends a trailing `/` when missing.

/// The public base URL, defaulting to `/RestBundle/<variant>/`.
pub(in crate::Bundle::Workbench) fn Fn(
	Base: &str,

	Variant: &str,
) -> Result<String> {
	let mut Value = match Base.trim() {
		"" => format!("/RestBundle/{Variant}/"),

		Other => Other.to_string(),
	};

	if !Value.starts_with('/') {
		bail!("baseURL must start with `/`: {Value}");
	}

	if !Value.ends_with('/') {
		Value.push('/');
	}

	Ok(Value)
}

use anyhow::{Result, bail};
