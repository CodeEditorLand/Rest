//! # Test::FactSnapshot::SidePassCache::Probe: probe decisions, catalog surfaces, schema outputs and stale payload validation
//!
//! ## Contract
//!
//! - `CatalogSurfacesObjectRoundtrip`: ExtensionCatalog records its
//!   contribution surfaces as a content-addressed section object; a hit
//!   decodes the same surfaces, and deleting the object turns the next probe
//!   into `Output_Missing` until re-recorded.
//! - `ColdWarmInputChangeAndRemoval`: cold probe misses; recording a marker
//!   makes a warm probe hit with the exact stored rows; changing the semantic
//!   input file misses with `Input_Changed` and a new record makes it warm
//!   again; removing/changing the store output misses with
//!   `Output_Changed`/`Output_Missing` and restoring rows returns to a hit;
//!   removing/recreating the input file misses then hits; removing the store
//!   file misses with `Output_Missing` and rewriting the same rows returns to
//!   a hit. Hit probes leave the table digest and rows unchanged (equivalence
//!   with uncached rows and idempotency).
//! - `RejectsForeignStageAndCurrentKeyStalePayload`: a marker with the right
//!   slot/identity but a foreign `Stage` is rejected as a miss and pruned; a
//!   current-key payload with a stale generator is rejected and pruned even
//!   without a store snapshot; `Record` heals both.
//! - `VSCodeSchemaFileOutputRemoval`: VSCodeSchema output digest covers its
//!   generated files; deleting one file misses until the file is restored.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own
//!   contract.

#[path = "Probe/CatalogSurfacesObjectRoundtrip.rs"]
pub mod CatalogSurfacesObjectRoundtrip;

#[path = "Probe/ColdWarmInputChangeAndRemoval.rs"]
pub mod ColdWarmInputChangeAndRemoval;

#[path = "Probe/RejectsForeignStageAndCurrentKeyStalePayload.rs"]
pub mod RejectsForeignStageAndCurrentKeyStalePayload;

#[path = "Probe/VSCodeSchemaFileOutputRemoval.rs"]
pub mod VSCodeSchemaFileOutputRemoval;
