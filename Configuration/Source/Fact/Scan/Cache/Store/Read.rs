//! # Fact::Scan::Cache::Store::Read: decode one record from its Relative shard or miss
//!
//! ## Contract
//!
//! - `Fn(<Session>, <Relative>, <Key>) -> Option<Record::CacheRecordRow>`:
//!   reads the content-addressed key from the shard selected by `Relative` in
//!   the held typed redb cache session and decodes the shared envelope
//!   specialised to `Record::Data`; a missing, corrupt, foreign or undecodable
//!   record is `None`.
//! - `MUST` treat every external-data failure (missing key, corrupt bytes,
//!   foreign schema or key) as a miss, never as an error of the scan.
//!
//! ## Limits
//!
//! - Identity and payload validation belong to `Record::Into_Contribution` /
//!   `Record::Into_Symbols`, not here.

/// Read and decode one cache record from its `Relative` shard, or `None`.
pub fn Fn(
	Session: &super::Session,

	Relative: &str,

	Key: &str,
) -> Option<super::super::Record::CacheRecordRow> {
	let Envelope = Session.Read(Relative, Key)?;

	let Data = super::super::Record::Codec::Decode(&Envelope.Payload)?;

	Some(Hosted::FactScan::Record::FactScanRecordRow {
		Schema: Envelope.Schema,

		Key: Envelope.Key,

		Version: Envelope.Version,

		Relative: Envelope.Relative,

		Content_SHA256: Envelope.Content_SHA256,

		Kinds_SHA256: Envelope.Kinds_SHA256,

		Enums_SHA256: Envelope.Enums_SHA256,

		Data,
	})
}
