//! # Bundle: multi-file output
//!
//! ## Contract
//!
//! - `Fn(Configuration::Stage::Bundle::Struct) ->
//!   anyhow::Result<Outcome::Struct>`: builds the configured bundle through
//!   `Builder::Struct::Fn(Config).Build()`.
//! - `MUST NOT` default to a Node build: the default mode is single-file
//!   compilation, and Rolldown is `Mode::Enum::Rolldown`, selected by name.
//! - Refuses a build error from the builder (mechanism: `anyhow::Result`).
//!
//! ## Limits
//!
//! - It is the only entry point; mode dispatch and every write happen in
//!   `Builder` under its one `OutputDir`.

pub mod AssetGraph;

pub mod Builder;

pub mod Entry;

pub mod Fn;

pub mod Manifest;

pub mod Mode;

pub mod Outcome;

pub mod ResourceTable;

pub mod Rolldown;

pub mod Workbench;
