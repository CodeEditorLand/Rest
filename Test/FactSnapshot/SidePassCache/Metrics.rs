//! # Test::FactSnapshot::SidePassCache::Metrics: summary metrics, counters and whole-stage hit zero summaries
//!
//! ## Contract
//!
//! - `RecordStageHitEmitsZeroSummary`: a whole-stage Fact cache hit records a
//!   fresh zero summary instead of retaining a stale one.
//! - `SummaryAndHostedCacheCounters`: `Summary::Line`, the process-local
//!   `Counters` holder and `Hosted::Cache::Metrics::Shared`
//!   hit/miss/write/pruned counters reflect probe/record/prune decisions.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own
//!   contract.

#[path = "Metrics/RecordStageHitEmitsZeroSummary.rs"]
pub mod RecordStageHitEmitsZeroSummary;

#[path = "Metrics/SummaryAndHostedCacheCounters.rs"]
pub mod SummaryAndHostedCacheCounters;
