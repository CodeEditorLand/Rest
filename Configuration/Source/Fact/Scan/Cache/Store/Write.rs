//! # Fact::Scan::Cache::Store::Write: atomic immutable record write
//!
//! ## Contract
//!
//! - `Fn(<Session>, <Record>) -> Result<bool, String>`: encodes the record into
//!   the typed binary envelope and buffers it in the `Record.Relative` shard's
//!   bounded batch on the held sharded session; refuses a record whose `Schema`
//!   is not `Cache::Schema` or whose `Key` is empty; returns `Ok(false)` when
//!   the buffered or stored record bytes already equal the encoding (or that
//!   shard session is a read-only advisory fallback) and `Ok(true)` when this
//!   call created or healed the record.
//! - `MUST` replace an existing record only when its record bytes differ (a
//!   corrupt or foreign record under the same key is healed); a writer that
//!   stored the identical bytes turns the race into `Ok(false)`.
//! - `MUST NOT` expose a partially written record: redb commits each buffered
//!   batch atomically in one transaction.
//!
//! ## Limits
//!
//! - Advisory: a crash may lose a record, which only costs a recomputation.
//! - A failed batch commit is reported to the triggering write's caller, which
//!   counts it and keeps the computed value; the uncommitted batch is lost and
//!   recomputed on a later scan.

/// Write one record atomically, healing a differing record under the same key.
pub fn Fn(
	Session: &super::Session,

	Record: &super::super::Record::CacheRecordRow,
) -> Result<bool, String> {
	let Payload = super::super::Record::Codec::Encode(&Record.Data)?;

	let Envelope = ::Store::Cache::FactScan::Record::Envelope {
		Schema: Record.Schema.clone(),

		Key: Record.Key.clone(),

		Version: Record.Version.clone(),

		Relative: Record.Relative.clone(),

		Content_SHA256: Record.Content_SHA256.clone(),

		Kinds_SHA256: Record.Kinds_SHA256.clone(),

		Enums_SHA256: Record.Enums_SHA256.clone(),

		Payload,
	};

	Session.Write(&Envelope)
}
