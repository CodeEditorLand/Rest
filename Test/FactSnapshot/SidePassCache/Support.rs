//! # Test::FactSnapshot::SidePassCache::Support: shared side-pass cache fixtures, inputs and helpers
//!
//! ## Contract
//!
//! - `Cache`: persistent and prune managers, side-pass cache key and marker
//!   path, and the store snapshot helper.
//! - `Input`: the lifecycle input file path and the all/override semantic
//!   input digest helpers.
//! - `Row`: lifecycle phase, extension catalog and surface inventory store
//!   row fixtures.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own
//!   contract.

#[path = "Support/Cache.rs"]
pub mod Cache;

#[path = "Support/Input.rs"]
pub mod Input;

#[path = "Support/Row.rs"]
pub mod Row;
