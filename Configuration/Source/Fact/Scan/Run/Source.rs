//! # Fact::Scan::Run::Source: one candidate file's path, text and digest
//!
//! ## Contract
//!
//! - `Struct`: one candidate file: its path, walk-relative name, the text read
//!   once for both the symbol pre-pass and the per-file collector, the byte
//!   length of that text, and its SHA-256 computed once from the same text (the
//!   cache key and every row's `SourceSHA256` use this one digest).
//!
//! ## Limits
//!
//! - It is the walk's own carrier, used only by `With`; `SHA` is `None` exactly
//!   when the read failed (`Text` is `None`).

/// One candidate file: its path, walk-relative name, text and content digest.
///
/// Implementation detail: `Source` is the walk's own carrier, used only by
/// `With`.
pub(super) struct Struct {

	pub(super) Path:std::path::PathBuf,

	pub(super) Relative:String,

	pub(super) Text:Option<String>,

	/// SHA-256 of `Text`, computed once in the read phase.
	pub(super) SHA:Option<String>,

	/// Byte length of `Text` (zero when the read failed).
	pub(super) Bytes:u64,
}
