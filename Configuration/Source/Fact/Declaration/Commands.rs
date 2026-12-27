//! # Fact::Declaration::Commands: the commands the source registers
//!
//! ## Contract
//!
//! - `From(<Text>, &Program) -> Vec<Store::Contract::Command::Type>`: collects
//!   command ids only from `registerCommand('id', ...)` and
//!   `registerCommandAlias('alias', ...)` calls (bare or member), each with the
//!   line of the call. A file-local string constant used as the first argument
//!   resolves to its value; the constant declaration itself is not a row (the
//!   call site is the evidence).
//! - `MUST` resolve a file-local string constant used as a
//!   `registerCommand`/`registerCommandAlias` first argument (mechanism:
//!   `Consts` map).
//! - `MUST` record a `registerCommand` first argument verbatim (mechanism:
//!   `Push_With`).
//! - Refuses a non-string or unresolved id (mechanism: `Option`/`match`).
//! - `MUST` emit no row for an empty id: `registerKeybindingRule({ id: '' })`
//!   is a keybinding-only rule, not a command registration (mechanism:
//!   `Push_With` early return).
//!
//! ## Limits
//!
//! - `Module`, `Side` and `SourceSHA256` are left empty; only `ID`, `Line` and
//!   `Derivation` are filled.
//! - Constants are collected only from `const`/`let` string literal or `TSAs`
//!   string initializers in the same file.
//! - Object `id` properties, class `ID` fields and `new APICommand(...)` are
//!   not registration sites and emit no rows; the oracle counts only
//!   `registerCommand`/`registerCommandAlias` calls.
//! - Parse failures are the caller's (`Fact::Scan`) responsibility.
//!
//! Because: commands are part of the capability surface an Element must keep,
//! route or decide, so deriving them from source replaces hand-written lists.

pub mod Collector;

pub mod From;
