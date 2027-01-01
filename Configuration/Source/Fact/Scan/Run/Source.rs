//! # Fact::Scan::Run::Source: one candidate file's path, text, digest and index
//!
//! ## Contract
//!
//! - `RunSourceRow`: one candidate file: its path, walk-relative name, the text
//!   read once for both the symbol pre-pass and the per-file collector, the
//!   byte length of that text, its SHA-256 computed once from the same text
//!   (the cache key and every row's `SourceSHA256` use this one digest), the
//!   file metadata `Stamp` (`Hosted::Derivation::Incremental::Stamp`: size,
//!   mtime, change/ctime, creation, file id, volume, attributes and trust), and
//!   the per-file index entry read for the path.
//! - `Ensure_Text`: reads the file text on demand when the index fast path
//!   skipped it; a content hash that differs from the index entry clears the
//!   entry so the file is re-collected and a fresh index record is written. A
//!   read failure clears the digest and leaves the entry for manifest
//!   retention.
//! - `MUST` set `Index_Matched` only when the candidate stamp is a trusted
//!   regular-file stamp and equals the stored index entry's trusted stamp field
//!   for field; only then is the entry's content digest trusted without reading
//!   the file.
//!
//! ## Limits
//!
//! - It is the walk's own carrier, used only by `With`; `SHA` is `None` exactly
//!   when the read failed (`Text` is `None`) or before an index fast-path file
//!   is read on demand.
//! - `Read` records whether the text was read from disk in this scan; `Bytes`
//!   is the file's byte length (zero when the read failed).

/// One candidate file: its path, walk-relative name, text and content digest.
///
/// Implementation detail: `Source` is the walk's own carrier, used only by
/// `With`.
pub(super) struct RunSourceRow {
	pub(super) Path: std::path::PathBuf,

	pub(super) Relative: String,

	pub(super) Text: Option<String>,

	/// SHA-256 of `Text`, computed once in the read phase or carried by a
	/// matching per-file index entry before the text is read.
	pub(super) SHA: Option<String>,

	/// Byte length of the file text (zero when the read failed).
	pub(super) Bytes: u64,

	/// Metadata stamp of the file (size, mtime, change/ctime, creation, file
	/// id, volume, attributes, trust); `None` when the metadata read failed.
	pub(super) Stamp: Option<Hosted::Derivation::Incremental::Stamp>,

	/// The valid per-file index entry read for this path, when the cache is
	/// enabled and the record is present and well formed.
	pub(super) Index: Option<Cache::Index::Entry>,

	/// Whether the index entry's trusted stamp matched the candidate's trusted
	/// stamp, so the text was not read in the read phase.
	pub(super) Index_Matched: bool,

	/// Whether a per-file index record exists for the path after this scan
	/// (the old entry or the one written by the collector).
	pub(super) Indexed: bool,

	/// Whether the text was read from disk in this scan.
	pub(super) Read: bool,

	/// Whether reading the candidate failed (missing or unreadable file).
	pub(super) Read_Failed: bool,
}

impl RunSourceRow {
	/// Read the file text on demand when the index fast path skipped it;
	/// returns whether text is available. A content hash that differs from the
	/// index entry invalidates the entry so the collector re-collects the file
	/// and writes a fresh index record.
	pub(super) fn Ensure_Text(&mut self) -> bool {
		if self.Text.is_some() {
			return true;
		}

		if self.Read_Failed {
			return false;
		}

		match std::fs::read_to_string(&self.Path) {
			Ok(Text) => {
				let Bytes = Text.len() as u64;

				let SHA = Hosted::Digest::Bytes::Fn(Text.as_bytes());

				if self.SHA.as_deref() != Some(SHA.as_str()) {
					self.SHA = Some(SHA);

					self.Index = None;

					self.Index_Matched = false;

					self.Indexed = false;
				}

				self.Bytes = Bytes;

				self.Text = Some(Text);

				self.Read = true;

				true
			},

			Err(_) => {
				self.Read_Failed = true;

				self.SHA = None;

				self.Index_Matched = false;

				self.Bytes = 0;

				false
			},
		}
	}
}

use super::super::Cache;
