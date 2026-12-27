//! # Fact::Scan::Cache::Record: one immutable cache record and its validation
//!
//! ## Contract
//!
//! - `Struct`: the envelope every cache record carries: `Schema`, `Key`,
//!   `Version`, `Relative`, `Content_SHA256`, `Kinds_SHA256`, `Enums_SHA256`
//!   and the typed `Data`.
//! - `Data`: `Contribution(Partial::Struct)` for one file's collected rows, or
//!   `Symbols { Enums, Consts }` for one file's enum/const pairs.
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

/// One cache record: an identity envelope and the cached value.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Record schema tag (`Cache::Schema`).
	pub Schema:String,

	/// The content-addressed key that names this record.
	pub Key:String,

	/// The collector version the value was produced with.
	pub Version:String,

	/// The walk-relative path of the file.
	pub Relative:String,

	/// The SHA-256 of the file content the value was produced from.
	pub Content_SHA256:String,

	/// The digest of the declared fact kinds (contributions only).
	pub Kinds_SHA256:String,

	/// The digest of the merged enum/const table (contributions only).
	pub Enums_SHA256:String,

	/// The cached value.
	pub Data:Data,
}

/// The typed value one record holds.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(tag = "Kind", content = "Value")]
pub enum Data {
	/// One file's collected contributions.
	Contribution(super::super::Partial::Struct),

	/// One file's extracted enum and const pairs.
	Symbols { Enums:Vec<(String, String)>, Consts:Vec<(String, String)> },
}

impl Struct {
	/// A contribution record for one file.
	pub fn Contribution(
		Key:&str,
		Version:&str,
		Relative:&str,
		Content_SHA256:&str,
		Kinds_SHA256:&str,
		Enums_SHA256:&str,
		Payload:super::super::Partial::Struct,
	) -> Self {
		Struct {
			Schema:super::Schema.to_string(),

			Key:Key.to_string(),

			Version:Version.to_string(),

			Relative:Relative.to_string(),

			Content_SHA256:Content_SHA256.to_string(),

			Kinds_SHA256:Kinds_SHA256.to_string(),

			Enums_SHA256:Enums_SHA256.to_string(),

			Data:Data::Contribution(Payload),
		}
	}

	/// A symbol record for one file.
	pub fn Symbols(
		Key:&str,
		Version:&str,
		Relative:&str,
		Content_SHA256:&str,
		Enums:Vec<(String, String)>,
		Consts:Vec<(String, String)>,
	) -> Self {
		Struct {
			Schema:super::Schema.to_string(),

			Key:Key.to_string(),

			Version:Version.to_string(),

			Relative:Relative.to_string(),

			Content_SHA256:Content_SHA256.to_string(),

			Kinds_SHA256:String::new(),

			Enums_SHA256:String::new(),

			Data:Data::Symbols { Enums, Consts },
		}
	}

	/// Accept this record as the contribution of `Relative` at `Key` and the
	/// given identity digests, or reject it as a miss.
	pub fn Into_Contribution(
		self,
		Key:&str,
		Version:&str,
		Relative:&str,
		Content_SHA256:&str,
		Kinds_SHA256:&str,
		Enums_SHA256:&str,
	) -> Option<super::super::Partial::Struct> {
		if self.Schema != super::Schema
			|| self.Key != Key
			|| self.Version != Version
			|| self.Relative != Relative
			|| self.Content_SHA256 != Content_SHA256
			|| self.Kinds_SHA256 != Kinds_SHA256
			|| self.Enums_SHA256 != Enums_SHA256
		{
			return None;
		}

		let Data::Contribution(Payload) = self.Data else {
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

	/// Accept this record as the symbol pairs of `Relative` at `Key` and the
	/// given identity, or reject it as a miss.
	pub fn Into_Symbols(
		self,
		Key:&str,
		Version:&str,
		Relative:&str,
		Content_SHA256:&str,
	) -> Option<(Vec<(String, String)>, Vec<(String, String)>)> {
		if self.Schema != super::Schema
			|| self.Key != Key
			|| self.Version != Version
			|| self.Relative != Relative
			|| self.Content_SHA256 != Content_SHA256
		{
			return None;
		}

		match self.Data {
			Data::Symbols { Enums, Consts } => Some((Enums, Consts)),

			_ => None,
		}
	}
}
