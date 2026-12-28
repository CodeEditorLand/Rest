//! # Model::Plan::Read: typed store readers for each projection
//!
//! ## Contract
//!
//! - Each child reads one fact table (`services`, `schemas`, `commands`,
//!   `conditions`, `proxies`, `channels`, `extensions`, `workarounds`) as typed
//!   rows from the shared `Knowledge.redb` store.
//!
//! ## Limits
//!
//! - A missing store is an error from the reader; callers that choose a default
//!   collapse it to an empty row set.

pub mod Channels;

pub mod Commands;

pub mod Conditions;

pub mod Extensions;

pub mod Proxies;

pub mod Schemas;

pub mod Services;

pub mod Workarounds;
