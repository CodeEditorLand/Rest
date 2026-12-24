//! # Model::Plan::Read: store-or-generated-tree readers for each projection
//!
//! ## Contract
//!
//! - Each child reads one fact table (`services`, `schemas`, `commands`,
//!   `conditions`, `proxies`, `channels`, `extensions`, `workarounds`) from
//!   the store when `Knowledge.redb` exists, else the generated
//!   `Generated/Fact/<table>.json` tree.
//!
//! ## Limits
//!
//! - A missing tree reads as an empty row set.

pub mod Channels;

pub mod Commands;

pub mod Conditions;

pub mod Extensions;

pub mod Proxies;

pub mod Schemas;

pub mod Services;

pub mod Workarounds;
