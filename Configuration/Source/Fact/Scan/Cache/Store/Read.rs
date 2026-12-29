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
	Session.Read::<super::super::Record::Data>(Key)
}
