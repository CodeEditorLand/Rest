//! # CLI::Run::Service: the verbs that serve, record and store
//!
//! ## Contract
//!
//! - `Provider`: print the provider-owned defines for shell entry points.
//! - `Record`: one way a store table write is reported.
//! - `Server`: the `Server` verb.
//! - `Store`: where the store is, read the one way.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Provider;

pub mod Record;

pub mod Server;

pub mod Store;
