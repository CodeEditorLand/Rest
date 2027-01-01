//! # Fact::Scan::Cache::Version: the semantic version every key carries
//!
//! ## Contract
//!
//! - `Fn() -> String`: delegates to `Hosted::FactScan::Version::Fn` with Rest's
//!   `Collector_Version` and the payload codec's `Record::Codec::Version`,
//!   producing `<Schema>|<Collector_Version>|<Codec_Version>`.
//! - `MUST` be purely semantic: a rebuilt `Rest` binary, a changed executable
//!   size or modification time and an unrelated package-version bump keep the
//!   same version, so warm fact-cache records stay valid across rebuilds.
//! - Bump `Collector_Version` when any per-file collector, the symbol pre-pass
//!   or the OXC parse facade changes what a file contributes; bump
//!   `Record::Codec::Version` when the payload codec or payload shape changes;
//!   `Schema` changes only with the envelope layout. Any bump changes every key
//!   and envelope `Version`, so old records miss and the bounded prune evicts
//!   the stale generation.
//!
//! ## Limits
//!
//! - A semantic extraction change without a version bump is not detected; the
//!   version trusts the producer's bump discipline.
//! - Alternating debug and release builds share one generation now; a stale
//!   generation left by the old executable-stamped version is evicted by the
//!   bounded prune (any envelope whose `Version` differs from the current
//!   configuration `Version`).

/// The semantic schema, collector and payload codec version.
pub fn Fn() -> String {

	Hosted::FactScan::Version::Fn(
		super::Collector_Version,

		super::Record::Codec::Version,
	)
}
