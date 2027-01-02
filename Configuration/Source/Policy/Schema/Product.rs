//! # Policy::Schema::Product: product policy table: product identity replacements derived from the generated ProductIdentity projection
//!
//! ## Contract
//!
//! - `Replacement`: product identity replacements derived from Common::Generated::ProductIdentity.
//!
//! ## Limits
//!
//! - Each family declares its own `Kind`, `ImplKind`, `Preset` and `Containers` leaves.

pub mod Replacement;
