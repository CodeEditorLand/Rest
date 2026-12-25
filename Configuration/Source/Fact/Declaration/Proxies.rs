//! # Fact::Declaration::Proxies: the extension-host RPC proxies VSCode declares
//!
//! ## Contract
//!
//! - `From(<Text>, &Program) -> Vec<Store::Contract::Proxy::Type>`: every
//!   `createProxyIdentifier<Shape>('Name')` hit from `Fact::Analysis::Match`
//!   with the `Proxies` row, with `ID`, `Interface` (type arguments), `Line`
//!   and derivation `oxc:createProxyIdentifier`.
//! - `From_With(<Text>, &Program, &[Store::Knowledge::FactKind::Type])`: the
//!   same with the caller's declared fact kinds, so a per-file scan does not
//!   rebuild the table.
//! - `Declared(<Protocol>) -> Vec<Store::Contract::Proxy::Type>`: every channel
//!   in the parsed `Schema::Protocol` as a `Store::Contract::Proxy` row with
//!   `ID` the channel name, `Interface` its shape and derivation
//!   `oxc:createProxyIdentifier-declared`.
//! - `MUST` keep the `Proxies` pattern in
//!   `Fact::Analysis::Kinds::Defaults::Fn()` as the source of the match; this
//!   module only maps its hits (mechanism: `Fact::Analysis::Match`).
//! - Refuses a hit whose `ID` is not `Proxies` and a proxy without a constant
//!   key by emitting no row (mechanism: filter/`Option`).
//!
//! ## Limits
//!
//! - `Module`, `Side` and `SourceSHA256` are left empty; only `ID`,
//!   `Interface`, `Line` and `Derivation` are filled.
//! - `Schema::Protocol` retains only `MainThread` channels and no source spans,
//!   so declared rows leave `Module`, `Line`, `Side` and `SourceSHA256`
//!   empty/`None`.
//! - Parse failures are the caller's (`Fact::Scan`) responsibility.
//!
//! Because: the extension-host RPC surface is what the IPC component mirrors,
//! so deriving proxy identifiers from source replaces hand-written lists.

pub mod Declared;

pub mod From;

pub mod From_With;
