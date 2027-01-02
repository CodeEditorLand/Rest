//! # Test::FactSnapshot::SidePassCache::Store: sharded store equivalence, migration, seal audit and batch atomicity
//!
//! ## Contract
//!
//! - `FailedBatchPreservesMarkerRowsAndShards`: a failed batched side-pass
//!   publish rolls back rows/shards and leaves the prior marker valid; a
//!   committed batch requires a fresh `Record` to hit.
//! - `ShardMigrationCompactionAndShardedStoreEquivalence`: a
//!   shard-published/sealed store equals the direct store (rows, shard
//!   digests, `Shard::Verify`); `Shard::Migrate` and `Derived::Compact`
//!   preserve the side-pass hit, while a sharded row change invalidates and
//!   is pruned.
//! - `StoreShardMigrationSealAndSchemaAudit`: unsealed-store shard migration,
//!   shard manifest tamper/reseal and `Seal::All` preserve the side-pass hit
//!   because the marker verifies family tables, not manifests.
//! - `UnaffectedByShardedFactCacheMigrationAndCompaction`: sharded fact-cache
//!   legacy migration, prune and compaction leave the side-pass marker,
//!   entries and stage-cache root untouched.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own
//!   contract.

#[path = "Store/FailedBatchPreservesMarkerRowsAndShards.rs"]
pub mod FailedBatchPreservesMarkerRowsAndShards;

#[path = "Store/ShardMigrationCompactionAndShardedStoreEquivalence.rs"]
pub mod ShardMigrationCompactionAndShardedStoreEquivalence;

#[path = "Store/StoreShardMigrationSealAndSchemaAudit.rs"]
pub mod StoreShardMigrationSealAndSchemaAudit;

#[path = "Store/UnaffectedByShardedFactCacheMigrationAndCompaction.rs"]
pub mod UnaffectedByShardedFactCacheMigrationAndCompaction;
