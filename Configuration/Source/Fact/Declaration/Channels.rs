//! # Fact::Declaration::Channels: the IPC channels VSCode registers, read from its source
//!
//! ## Contract
//!
//! - `From(<Text>, &Program) -> Vec<Store::Contract::Channel::Type>`: collects
//!   `registerChannel(<Key>, <handler>)` rows from one parsed program.
//! - `From_With(<Text>, &Program, &[Store::Knowledge::FactKind::Type],
//!   &BBTreeMap) -> Vec<Store::Contract::Channel::Type>`: the same with an
//!   external enum table so an enum-member channel id resolves to its string
//!   value.
//! - `MUST` resolve a bare identifier handler to its `const`/`let` initializer
//!   in the same file (whitespace-normalised, capped at 160 chars) and take the
//!   service from the hit or the first service-shaped identifier in the handler
//!   text (mechanism: `Initializer::From_Program`/`Match::Target::Service::Fn`).
//! - Refuses a hit whose `ID` is not `Channels` and a `registerChannel` call
//!   whose first argument is not a constant key (mechanism: filter/`Option`).
//!
//! ## Limits
//!
//! - `Module`, `Side` and `SourceSHA256` are left empty and the provider is not
//!   recorded here; only `ID`, `Line`, `Target` and `Service` are filled.
//! - Parse failures and test-fixture filtering belong to the caller
//!   (`Fact::Scan`), not this module.
//!
//! Because: the pattern is the `Channels` row in
//! `Fact::Analysis::Kinds::Defaults::Fn()`; the generic `Fact::Analysis::Match`
//! matcher does the walk and this module maps its hits to
//! `Store::Contract::Channel` rows.

pub mod From;

pub mod From_With;

pub mod Initializer;
