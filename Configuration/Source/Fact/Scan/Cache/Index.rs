//! # Fact::Scan::Cache::Index: per-file scan index entry
//!
//! ## Contract
//!
//! - `Entry`: one file's persisted scan index: the file's metadata `Stamp`
//!   (`Hosted::Derivation::Incremental::Stamp`: size, modification time
//!   nanoseconds, change/ctime time, creation time, file id/inode,
//!   volume/device, attributes, `Is_File` and `Trusted`), whether the file
//!   needs the symbol pre-pass, and its coverage summary (`Scanned` or
//!   `Skipped`). The content SHA-256 is the record envelope's `Content_SHA256`;
//!   the parsed fact rows are the content-addressed contribution record that
//!   hash addresses (one owner, no duplicate rows).
//! - `Of_Partial(<Stamp>, <Needs_Symbols>, <Partial>) -> Entry`: builds the
//!   entry of one collected file.
//! - `Entry::Is_Valid`: true only when exactly one of `Scanned` and `Skipped`
//!   is set, the coverage invariant of `Partial::ScanPartial`.
//! - `Entry::Trusted`: true only when the stored stamp is a trusted regular
//!   file stamp (`Stamp.Is_File && Stamp.Trusted`).
//! - `MUST` treat any stamp field mismatch or an untrusted stored/current stamp
//!   as an index miss; the content hash is trusted only after full equality of
//!   two trusted stamps. The metadata reader and platform trust rules stay with
//!   the shared `Hosted::Derivation::Incremental::Stamp` owner (Unix ctime,
//!   inode and device; Windows change time, NTFS file index, volume serial,
//!   creation time and attributes; other platforms untrusted).
//!
//! ## Limits
//!
//! - The fast path trusts the filesystem's metadata change signals; a content
//!   change that keeps every stamp field equal (or a writer able to forge every
//!   metadata field the OS exposes) is detected only when a cached record is
//!   missing or corrupt and the file is read anyway.
//! - On platforms or filesystems where the stamp is untrusted, the index never
//!   matches: the scan reads and hashes the file, reuses the content-addressed
//!   records when the hash matches, and refreshes the index entry.
//! - The entry is advisory: a missing, corrupt or mismatched record falls back
//!   to reading, hashing and collecting the file.

/// One file's persisted scan index entry.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Entry {
	/// Metadata stamp of the file the entry describes.
	pub Stamp: Hosted::Derivation::Incremental::Stamp,

	/// Whether the file text mentions `enum ` or a quoted `const ` and needs
	/// the symbol pre-pass.
	pub Needs_Symbols: bool,

	/// Whether the file was read, parsed and collected.
	pub Scanned: bool,

	/// Whether the file was skipped because the read or parse failed.
	pub Skipped: bool,
}

impl Entry {
	/// Build the entry of one collected file.
	pub fn Of_Partial(
		Stamp: Hosted::Derivation::Incremental::Stamp,

		Needs_Symbols: bool,

		Partial: &super::super::Partial::ScanPartial,
	) -> Self {
		Entry {
			Stamp,

			Needs_Symbols,

			Scanned: Partial.Scanned == 1,

			Skipped: Partial.Skipped == 1,
		}
	}

	/// Whether the coverage summary is one of the two valid states.
	pub fn Is_Valid(&self) -> bool { self.Scanned ^ self.Skipped }

	/// Whether the stored stamp is a trusted regular-file stamp.
	pub fn Trusted(&self) -> bool { self.Stamp.Is_File && self.Stamp.Trusted }
}
