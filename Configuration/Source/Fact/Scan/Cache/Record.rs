//! # Fact::Scan::Cache::Record: one immutable cache record and its validation
//!
//! ## Contract
//!
//! - `CacheRecordRow`: `Hosted::FactScan::Record::CacheRecordRow<Data>` - the
//!   shared envelope (`Schema`, `Key`, `Version`, `Relative`, `Content_SHA256`,
//!   `Kinds_SHA256`, `Enums_SHA256`, `Data`).
//! - `Codec`: the compact binary payload codec for `Data` (postcard with an
//!   explicit payload tag byte; no JSON intermediate).
//! - `Data`: `Contribution(Partial::ScanPartial)` for one file's collected
//!   rows, `Symbols { Enums, Consts }` for one file's enum/const pairs,
//!   `Index(Index::Entry)` for one file's path-keyed scan index entry, or
//!   `Index_Manifest(Vec<String>)` for the sorted indexed-path manifest.
//! - `Contribution`/`Symbols`/`Index`/`Index_Manifest`: build a contribution,
//!   symbol, per-file index or manifest record envelope.
//! - `Into_Contribution`/`Into_Symbols`: accept a decoded record only when
//!   every identity field equals the lookup that produced it and the payload is
//!   internally consistent (`Module == Relative`, `Scanned + Skipped == 1`);
//!   anything else is `None`, a cache miss.
//! - `Into_Index`: accept a decoded path-keyed index record only when the path
//!   identity (`Schema`, `Key`, `Version`, `Relative`) matches, the envelope
//!   carries a non-empty content SHA-256 and the entry's coverage summary is
//!   one of the two valid states (`Scanned` xor `Skipped`); the content hash
//!   lives in the envelope because the path is the lookup before the file is
//!   read.
//! - `Into_Index_Manifest`: accept a decoded manifest record only when the
//!   schema, key and version match; anything else is `None`, a cache miss.
//! - `MUST` never panic on a decoded record: a corrupt or foreign record is
//!   rejected, not trusted.
//!
//! ## Limits
//!
//! - Validation is structural identity plus the payload invariants; it does not
//!   re-run the collectors.
//! - A record is advisory: callers fall back to computing the value.

pub mod Codec;

/// The typed value one Rest fact-scan record holds.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(tag = "Kind", content = "Value")]
pub enum Data {
	/// One file's collected contributions.
	Contribution(super::super::Partial::ScanPartial),

	/// One file's extracted enum and const pairs.
	Symbols { Enums: Vec<(String, String)>, Consts: Vec<(String, String)> },

	/// One file's persisted scan index entry (path-keyed).
	Index(super::Index::Entry),

	/// The sorted walk-relative paths that have a per-file index entry.
	Index_Manifest(Vec<String>),
}

/// The shared record envelope specialised to Rest's payload.
pub type CacheRecordRow = Hosted::FactScan::Record::FactScanRecordRow<Data>;

/// A contribution record for one file.
pub fn Contribution(
	Key: &str,

	Version: &str,

	Relative: &str,

	Content_SHA256: &str,

	Kinds_SHA256: &str,

	Enums_SHA256: &str,

	Payload: super::super::Partial::ScanPartial,
) -> CacheRecordRow {
	CacheRecordRow::New(
		Key,
		Version,
		Relative,
		Content_SHA256,
		Kinds_SHA256,
		Enums_SHA256,
		Data::Contribution(Payload),
	)
}

/// A symbol record for one file.
pub fn Symbols(
	Key: &str,

	Version: &str,

	Relative: &str,

	Content_SHA256: &str,

	Enums: Vec<(String, String)>,

	Consts: Vec<(String, String)>,
) -> CacheRecordRow {
	CacheRecordRow::New(
		Key,
		Version,
		Relative,
		Content_SHA256,
		"",
		"",
		Data::Symbols { Enums, Consts },
	)
}

/// A per-file scan index record for one file.
pub fn Index(
	Key: &str,

	Version: &str,

	Relative: &str,

	Content_SHA256: &str,

	Entry: super::Index::Entry,
) -> CacheRecordRow {
	CacheRecordRow::New(
		Key,
		Version,
		Relative,
		Content_SHA256,
		"",
		"",
		Data::Index(Entry),
	)
}

/// The indexed-path manifest record.
pub fn Index_Manifest(
	Key: &str,

	Version: &str,

	Paths: Vec<String>,
) -> CacheRecordRow {
	CacheRecordRow::New(
		Key,
		Version,
		"",
		"",
		"",
		"",
		Data::Index_Manifest(Paths),
	)
}

/// Accept a decoded record as the contribution of `Relative` at `Key` and the
/// given identity digests, or reject it as a miss.
pub fn Into_Contribution(
	Record: CacheRecordRow,

	Key: &str,

	Version: &str,

	Relative: &str,

	Content_SHA256: &str,

	Kinds_SHA256: &str,

	Enums_SHA256: &str,
) -> Option<super::super::Partial::ScanPartial> {
	let Data::Contribution(Payload) = Record.Into_Data(
		Key,
		Version,
		Relative,
		Content_SHA256,
		Kinds_SHA256,
		Enums_SHA256,
	)?
	else {
		return None;
	};

	if Payload.Module != Relative
		|| Payload.Scanned > 1
		|| Payload.Skipped > 1
		|| Payload.Scanned + Payload.Skipped != 1
	{
		return None;
	}

	Some(Payload)
}

/// Accept a decoded record as the symbol pairs of `Relative` at `Key` and the
/// given identity, or reject it as a miss.
pub fn Into_Symbols(
	Record: CacheRecordRow,

	Key: &str,

	Version: &str,

	Relative: &str,

	Content_SHA256: &str,
) -> Option<(Vec<(String, String)>, Vec<(String, String)>)> {
	if !Record.Matches_Content(Key, Version, Relative, Content_SHA256) {
		return None;
	}

	match Record.Data {
		Data::Symbols { Enums, Consts } => Some((Enums, Consts)),

		_ => None,
	}
}

/// Accept a decoded record as the index entry of `Relative` at `Key` and
/// `Version`, returning the entry and its indexed content SHA-256, or reject
/// it as a miss.
pub fn Into_Index(
	Record: CacheRecordRow,

	Key: &str,

	Version: &str,

	Relative: &str,
) -> Option<(super::Index::Entry, String)> {
	if !Record.Matches_Path(Key, Version, Relative)
		|| Record.Content_SHA256.is_empty()
	{
		return None;
	}

	let Content_SHA256 = Record.Content_SHA256;

	let Data::Index(Entry) = Record.Data else {
		return None;
	};

	if !Entry.Is_Valid() {
		return None;
	}

	Some((Entry, Content_SHA256))
}

/// Accept a decoded record as the indexed-path manifest at `Key` and
/// `Version`, or reject it as a miss.
pub fn Into_Index_Manifest(
	Record: CacheRecordRow,

	Key: &str,

	Version: &str,
) -> Option<Vec<String>> {
	if Record.Schema != super::Schema
		|| Record.Key != Key
		|| Record.Version != Version
		|| !Record.Relative.is_empty()
		|| !Record.Content_SHA256.is_empty()
	{
		return None;
	}

	match Record.Data {
		Data::Index_Manifest(Paths) => Some(Paths),

		_ => None,
	}
}
