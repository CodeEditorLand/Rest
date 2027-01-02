//! # Test::Build::Extension::Plan::Entry: one planned upstream extension source file
//!
//! ## Contract
//!
//! - `Struct`: the internal plan row (`Path`, `Extension`, `Source`, `Output`, `Test`, `Suite`, `Source_SHA256`, `Source_Bytes`).
//!
//! ## Limits
//!
//! - Internal to `Plan` and `Run`; visibility is limited to `Test::Build::Extension`.

/// One planned upstream extension source file.
pub(in crate::Test::Build::Extension) struct Struct {
	pub(in crate::Test::Build::Extension) Path: PathBuf,

	pub(in crate::Test::Build::Extension) Extension: String,

	pub(in crate::Test::Build::Extension) Source: String,

	pub(in crate::Test::Build::Extension) Output: String,

	pub(in crate::Test::Build::Extension) Test: bool,

	pub(in crate::Test::Build::Extension) Suite: Option<String>,

	Source_SHA256: String,

	pub(in crate::Test::Build::Extension) Source_Bytes: u64,
}

use std::path::PathBuf;
