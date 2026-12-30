//! # Fact::Upstream::VSCodeSchema: VS Code's language-feature schema derived and published
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<usize, String>`: derives the VS Code schema model
//!   through `crate::Schema::Operation::Model_Fn::Fn` from the upstream
//!   `languageFeatures.ts` and `extHost.api.impl.ts` under the active Editor
//!   root (`crate::Fact::Upstream::Identity::Resolve_Path`), parses
//!   `extHost.protocol.ts` through
//!   `crate::Schema::Inventory::Parse::Protocol::Fn` and
//!   `crate::Schema::Protocol::Parse::Parse::Fn`, parses `vscode.d.ts` through
//!   `crate::Schema::Inventory::Parse::Fn`, publishes every derived row as a
//!   typed `Store::Upstream::VSCode*` family in `Target/Knowledge.redb` through
//!   `Write::Publish`, and emits the typed Mountain compile-time projection
//!   through `Write::Emit_Mountain`; returns the number of rows published.
//! - `MUST` compute the Editor root from
//!   `crate::Fact::Upstream::Identity::Resolve_Path` (registered
//!   `LAND_VSCODE_SOURCE` override or the pinned default), never from a
//!   hard-coded checkout path or a version assumption.
//! - `MUST` reuse the borrowed parser
//!   (`crate::Schema::Operation::Model_Fn::Fn`, the Rest parser, not
//!   `Store::Contract::Schema`) rather than re-deriving the model here
//!   (mechanism: one call into the Schema module).
//! - `MUST` write the parsed protocol, language-feature schema, declared API
//!   surfaces, declared `vscode.d.ts` types and the `vscode.d.ts` declaration
//!   inventory as typed store rows only; no JSON fact file is written.
//! - Refuses a parse failure, a repeated row key or an unwritable store or
//!   projection file as `Err` naming the cause.
//!
//! ## Limits
//!
//! - The schema sources lie inside the pinned VS Code tree but outside
//!   `Fact::Scan`, so this collector runs as a side pass from
//!   `CLI::Run::Inspect::Fact::Fn`, not from `Fact::Scan`.
//! - Publishes the typed rows and the generated Mountain projection; it does
//!   not touch the `Store::Contract` schema/proxy fact tables, which live as
//!   typed rows in `Target/Knowledge.redb`, not JSON files or pins.
//! - Does not sort or validate the model; rows are stored as parsed (redb key
//!   order makes every read deterministic).
//!
//! Because: Rest already owns the VS Code schema parser (`crate::Schema`), and
//! consumers read the typed `Store::Upstream::VSCode*` rows and the generated
//! Mountain projection; publishing the borrowed model there lets consumers read
//! one derived schema instead of hand-writing a copy.

pub mod Fn;

pub mod Write;
