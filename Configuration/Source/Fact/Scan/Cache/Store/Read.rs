//! # Fact::Scan::Cache::Store::Read: decode one record or miss
//!
//! ## Contract
//!
//! - `Fn(<Session>, <Key>) -> Option<Record::Struct>`: reads the
//!   content-addressed key from the held typed redb cache session and decodes
//!   the shared envelope specialised to `Record::Data`; a missing, corrupt,
//!   foreign or undecodable record is `None`.
//! - `MUST` treat every external-data failure (missing key, corrupt bytes,
//!   foreign schema or key) as a miss, never as an error of the scan.
//!
//! ## Limits
//!
//! - Identity and payload validation belong to `Record::Into_Contribution` /
//!   `Record::Into_Symbols`, not here.

/// Read and decode one cache record, or return `None` on any failure.
pub fn Fn(
	Session:&super::Session,

	Key:&str,
) -> Option<super::super::Record::Struct> {
	let Envelope = Session.Read(Key)?;

	let Data = super::super::Record::Codec::Decode(&Envelope.Payload)?;

	Some(Hosted::FactScan::Record::Struct {
		Schema:Envelope.Schema,

		Key:Envelope.Key,

		Version:Envelope.Version,

		Relative:Envelope.Relative,

		Content_SHA256:Envelope.Content_SHA256,

		Kinds_SHA256:Envelope.Kinds_SHA256,

		Enums_SHA256:Envelope.Enums_SHA256,

		Data,
	})
}
