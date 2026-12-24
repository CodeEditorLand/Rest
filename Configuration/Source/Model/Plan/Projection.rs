//! # Model::Plan::Projection: the projection declarations and their renders
//!
//! ## Contract
//!
//! - Each child declares one `Store::Projection!` for one fact table, emitting
//!   a plan (columns and `{Field}` templates) and a render function over the
//!   store's rows.
//! - `MUST` select only `Element == "Rest"` rows for `Workarounds`.
//!
//! ## Limits
//!
//! - A missing or null field renders as `-`; a missing tree reads as an empty
//!   row set.

pub mod Channels;

pub mod Commands;

pub mod Conditions;

pub mod Extensions;

pub mod Proxies;

pub mod Schemas;

pub mod Services;

pub mod Workarounds;
