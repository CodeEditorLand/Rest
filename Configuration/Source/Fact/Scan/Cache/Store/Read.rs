//! # Fact::Scan::Cache::Store::Read: decode one record or miss
//!
//! ## Contract
//!
//! - `Fn(<Config>, <Key>) -> Option<Record::Struct>`: delegates to
//!   `Hosted::FactScan::Store::Read::Fn`, reading `Path::Fn(Config, Key)` and
//!   decoding the shared envelope specialised to `Record::Data`; a missing,
//!   unreadable or undecodable record is `None`.
//! - `MUST` treat every external-data failure (missing file, I/O error,
//!   malformed JSON, foreign schema) as a miss, never as an error of the scan.
//!
//! ## Limits
//!
//! - Identity and payload validation belong to `Record::Into_Contribution` /
//!   `Record::Into_Symbols`, not here.

/// Read and decode one cache record, or return `None` on any failure.
pub fn Fn(
	Config:&Hosted::FactScan::Configuration::Struct,

	Key:&str,
) -> Option<super::super::Record::Struct> {

	Hosted::FactScan::Store::Read::Fn::<super::super::Record::Data>(Config, Key)
}
