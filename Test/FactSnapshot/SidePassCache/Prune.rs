//! # Test::FactSnapshot::SidePassCache::Prune: bounded prune eviction, orphan sweeps, invalidation and lease respect
//!
//! ## Contract
//!
//! - `EvictsRemovedStaleAndCorruptMarkers`: bounded GC removes markers for
//!   removed kinds, stale inputs/outputs, stale owner/schema payloads,
//!   corrupt payloads and corrupt envelopes, keeps valid markers and
//!   unrelated stage-cache namespaces, and heals through `Record`.
//! - `EvictsStaleGeneratorAndConfigurationMarkers`: stale
//!   generator/configuration identities miss with
//!   `Generator_Changed`/`Configuration_Changed` and prune evicts them.
//! - `PartialInputsKeepUnlistedKinds`: prune with an empty or partial
//!   current-input set still evicts removed kinds but keeps valid-kind
//!   markers; supplying a stale input then evicts the marker.
//! - `RespectsActiveLeaseAndEvictsAfterRelease`: a stale-input marker under
//!   an active slot lease survives prune (Probe reports `Input_Changed`), and
//!   after lease release prune evicts it and `Record` heals it. touched.
//! - `SweepsOrphanObjectsAndKeepsForeignNamespaces`: re-recording different
//!   surfaces sweeps the replaced object, prune sweeps standalone orphan
//!   objects, and foreign namespace markers/objects and colliding foreign
//!   names survive prune, kind invalidation and full invalidation.
//! - `SweepsOrphanedCatalogObjectAndInvalidateHooks`: a corrupt cached
//!   surfaces object misses and `Record` heals it; a stale catalog marker
//!   evicts and its orphaned surfaces object is swept; `Invalidate_Kind`
//!   evicts only the named kind and `Invalidate` evicts all side-pass markers
//!   and sweeps unreferenced objects.
//! - `ValidatesMarkerOutputsAndEnvelopeIdentity`: empty outputs, wrong output
//!   selector, wrong output digest and a stale envelope key over a current
//!   payload all miss and are evicted by prune; `Record` heals each.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own
//!   contract.

#[path = "Prune/EvictsRemovedStaleAndCorruptMarkers.rs"]
pub mod EvictsRemovedStaleAndCorruptMarkers;

#[path = "Prune/EvictsStaleGeneratorAndConfigurationMarkers.rs"]
pub mod EvictsStaleGeneratorAndConfigurationMarkers;

#[path = "Prune/PartialInputsKeepUnlistedKinds.rs"]
pub mod PartialInputsKeepUnlistedKinds;

#[path = "Prune/RespectsActiveLeaseAndEvictsAfterRelease.rs"]
pub mod RespectsActiveLeaseAndEvictsAfterRelease;

#[path = "Prune/SweepsOrphanObjectsAndKeepsForeignNamespaces.rs"]
pub mod SweepsOrphanObjectsAndKeepsForeignNamespaces;

#[path = "Prune/SweepsOrphanedCatalogObjectAndInvalidateHooks.rs"]
pub mod SweepsOrphanedCatalogObjectAndInvalidateHooks;

#[path = "Prune/ValidatesMarkerOutputsAndEnvelopeIdentity.rs"]
pub mod ValidatesMarkerOutputsAndEnvelopeIdentity;
