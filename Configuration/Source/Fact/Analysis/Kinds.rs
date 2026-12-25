//! # Fact::Analysis::Kinds: the fact families declared as patterns over the source AST
//!
//! ## Contract
//!
//! - `Defaults() -> Vec<Store::Knowledge::FactKind::Type>`: the ten declared
//!   fact families (`Commands`, `Services`, `Channels`, `ChannelUse`,
//!   `RemoteServiceMain`, `RemoteServiceShared`, `Proxies`, `Keybindings`,
//!   `ExtensionPoints`, `Menus`) as `Store::Knowledge::FactKind` rows: node
//!   kind, callee or member name, argument position or `index.property`, callee
//!   form, value form, fields and key.
//! - `Static() -> &'static [Store::Knowledge::FactKind::Type]`: the same table
//!   built once and cached, for read-only callers (a per-file scan must not
//!   rebuild it).
//! - `MUST` mark every returned row `Claimed: true` and `Side: "both"`
//!   (mechanism: `Row` closure).
//!
//! ## Limits
//!
//! - This module only supplies the table; `Fact::Analysis::Match` interprets it
//!   and `Store::Knowledge::FactKind` validates and writes rows.
//! - The row list is fixed at ten; adding a family means adding a row here.
//!
//! Because: the declarations live in the Element that holds OXC and reads the
//! source, while the store keeps the record and the table.

pub mod Defaults;

pub mod Static;
