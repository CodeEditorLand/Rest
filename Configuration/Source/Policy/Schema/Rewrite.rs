//! # Policy::Schema::Rewrite: rewrite policy tables: disabled payloads and rewrite-owned modules
//!
//! ## Contract
//!
//! - `PayloadDisabled`: payload names temporarily disabled without deleting their definitions.
//! - `OwnedModule`: tree-relative modules the resource rewrites own (live-watch recompile map).
//!
//! ## Limits
//!
//! - Each family declares its own `Kind`, `ImplKind`, `Preset` and `Containers` leaves.

pub mod OwnedModule;

pub mod PayloadDisabled;
