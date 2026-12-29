//! # Fact::Scan::Cache::Record: one immutable cache record and its validation
//!
//! ## Contract
//!
//! - `Struct`: `Hosted::FactScan::Record::Struct<Data>` — the shared envelope
//!   (`Schema`, `Key`, `Version`, `Relative`, `Content_SHA256`, `Kinds_SHA256`,
//!   `Enums_SHA256`, `Data`).
//! - `Codec`: the compact binary payload codec for `Data` (postcard with an
//!   explicit payload tag byte; no JSON intermediate).
//! - `Data`: `Contribution(Partial::Struct)` for one file's collected rows, or
//!   `Symbols { Enums, Consts }` for one file's enum/const pairs.
//! - `Contribution`/`Symbols`: build a contribution or symbol record envelope.
//! - `Into_Contribution`/`Into_Symbols`: accept a decoded record only when
//!   every identity field equals the lookup that produced it and the payload is
//!   internally consistent (`Module == Relative`, `Scanned + Skipped == 1`);
//!   anything else is `None`, a cache miss.
//! - `MUST` never panic on a decoded record: a corrupt or foreign record is
//!   rejected, not trusted.
//!
//! ## Limits
//!
//! - Validation is structural identity plus the two payload invariants; it does
//!   not re-run the collectors.
//! - A record is advisory: callers fall back to computing the value.

pub mod Codec;

/// The typed value one Rest fact-scan record holds.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(tag = "Kind", content = "Value")]
pub enum Data {
	/// One file's collected contributions.
	Contribution(super::super::Partial::Struct),

	/// One file's extracted enum and const pairs.
	Symbols { Enums:Vec<(String, String)>, Consts:Vec<(String, String)> },
}

/// The shared record envelope specialised to Rest's payload.
pub type Struct = Hosted::FactScan::Record::Struct<Data>;

/// A contribution record for one file.
pub fn Contribution(
	Key:&str,

	Version:&str,

	Relative:&str,

	Content_SHA256:&str,

	Kinds_SHA256:&str,

	Enums_SHA256:&str,

	Payload:super::super::Partial::Struct,
) -> Struct {
	Struct::New(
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
	Key:&str,

	Version:&str,

	Relative:&str,

	Content_SHA256:&str,

	Enums:Vec<(String, String)>,

	Consts:Vec<(String, String)>,
) -> Struct {
	Struct::New(
		Key,
		Version,
		Relative,
		Content_SHA256,
		"",
		"",
		Data::Symbols { Enums, Consts },
	)
}

/// Accept a decoded record as the contribution of `Relative` at `Key` and the
/// given identity digests, or reject it as a miss.
pub fn Into_Contribution(
	Record:Struct,

	Key:&str,

	Version:&str,

	Relative:&str,

	Content_SHA256:&str,

	Kinds_SHA256:&str,

	Enums_SHA256:&str,
) -> Option<super::super::Partial::Struct> {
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
	Record:Struct,

	Key:&str,

	Version:&str,

	Relative:&str,

	Content_SHA256:&str,
) -> Option<(Vec<(String, String)>, Vec<(String, String)>)> {
	if !Record.Matches_Content(Key, Version, Relative, Content_SHA256) {
		return None;
	}

	match Record.Data {
		Data::Symbols { Enums, Consts } => Some((Enums, Consts)),

		_ => None,
	}
}
