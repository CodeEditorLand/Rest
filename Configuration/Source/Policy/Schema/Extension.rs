//! # Policy::Schema::Extension: extension policy table: browser entry-source overrides
//!
//! ## Contract
//!
//! - `EntrySource`: manifest browser entries whose emitted bundle name differs from the source module.
//!
//! ## Limits
//!
//! - Each family declares its own `Kind`, `ImplKind`, `Preset` and `Containers` leaves.

pub mod EntrySource;
