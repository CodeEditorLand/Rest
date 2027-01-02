//! # Test::Build::Extension::Row::Module_Row: one compiled, helper or generated extension test output
//!
//! ## Contract
//!
//! - `Struct`: `Module`, `Kind`, `Suite`, `Extension`, `Source`, `Output`, `Source_SHA256`, `Source_Bytes`, `Output_SHA256`, `Output_Bytes`, `Format`.
//!
//! ## Limits
//!
//! - Public data row only; no behavior.

/// One compiled, helper or generated extension test output.
pub struct Struct {
	pub Module: Option<String>,

	pub Kind: &'static str,

	pub Suite: Option<String>,

	pub Extension: String,

	pub Source: String,

	pub Output: String,

	pub Source_SHA256: String,

	pub Source_Bytes: u64,

	pub Output_SHA256: String,

	pub Output_Bytes: u64,

	pub Format: &'static str,
}
