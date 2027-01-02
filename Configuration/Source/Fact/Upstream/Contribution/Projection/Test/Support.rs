//! # Fact::Upstream::Contribution::Projection::Test::Support: shared contribution projection fixtures
//!
//! ## Contract
//!
//! - Declares the fixture leaves: `Sample` (one contribution fact),
//!   `Sample_Commands`, `Sample_Menus` and `Sample_Keybindings` (scanned fact
//!   rows) and `Sample_Routes` (typed route rows).
//!
//! ## Limits
//!
//! - Inline deterministic fixtures only; no file system or live store access.

pub mod Sample;

pub mod Sample_Commands;

pub mod Sample_Keybindings;

pub mod Sample_Menus;

pub mod Sample_Routes;
