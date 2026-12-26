//! # Fact::Scan::Run::Source: one candidate file's path and text
//!
//! ## Contract
//!
//! - `Struct`: one candidate file: its path, walk-relative name and the text
//!   read once for both the enum pre-pass and the per-file collector.
//!
//! ## Limits
//!
//! - It is the walk's own carrier, used only by `With`.

/// One candidate file: its path, walk-relative name and the text read once
/// for both the enum pre-pass and the per-file collector.
///
/// Implementation detail: `Source` is the walk's own carrier, used only by
/// `With`.
pub(super) struct Struct {

	pub(super) Path:std::path::PathBuf,

	pub(super) Relative:String,

	pub(super) Text:Option<String>,
}
