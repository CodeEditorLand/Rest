//! # Fact::Upstream::VSCodeSchema: VS Code's language-feature schema derived and written
//!
//! ## Contract
//!
//! - `Fn(<Dir>) -> Result<usize, String>`: derives the VS Code schema model
//!   through `crate::Schema::Operation::Model_Fn::Fn` from the upstream
//!   `languageFeatures.ts` and `extHost.api.impl.ts` under the Editor root
//!   (`crate::Layout::Default::Fn::Fn().Dependency`), parses
//!   `extHost.protocol.ts` through
//!   `crate::Schema::Inventory::Parse::Protocol::Fn` and
//!   `crate::Schema::Protocol::Parse::Parse::Fn`, parses `vscode.d.ts` through
//!   `crate::Schema::Inventory::Parse::Fn`, serializes every model as pretty
//!   JSON and writes `<Dir>/vscode-schema.json`, `<Dir>/vscode-api.json`,
//!   `<Dir>/vscode-protocol.json`, `<Dir>/vscode-types.json` and
//!   `<Dir>/vscode-dts.json`; returns the number of files written (5).
//! - `MUST` compute the Editor root from
//!   `crate::Layout::Default::Fn::Fn().Dependency`
//!   (`../../Dependency/Microsoft/Dependency/Editor`), never from a hard-coded
//!   checkout path (mechanism: `Layout::Default`).
//! - `MUST` reuse the borrowed parser
//!   (`crate::Schema::Operation::Model_Fn::Fn`, the Rest parser, not
//!   `Store::Contract::Schema`) rather than re-deriving the model here
//!   (mechanism: one call into the Schema module).
//! - `MUST` write declared API surfaces, declared protocol inventory/proxy
//!   rows, declared `vscode.d.ts` types and the `vscode.d.ts` declaration
//!   inventory to the new declared tables only, leaving the existing fact
//!   tables and pins untouched.
//! - Refuses a parse failure or an unwritable directory/file as `Err` naming
//!   the path (mechanism: `Result`; the parser's messages already name the
//!   source file, and the write errors name the table path).
//!
//! ## Limits
//!
//! - The schema sources lie inside the pinned VS Code tree but outside
//!   `Fact::Scan`, so this collector runs as a side pass from
//!   `CLI::Run::Inspect::Fact::Fn`, not from `Fact::Scan`.
//! - Writes `vscode-schema.json`, `vscode-api.json`, `vscode-protocol.json`,
//!   `vscode-types.json` and `vscode-dts.json`; it does not touch the existing
//!   fact tables or pins (`surfaces.json`, `proxies.json`, `schemas.json`,
//!   ...).
//! - Does not sort or validate the model; it is written as parsed.
//! - Creates the directory when absent.
//!
//! Because: Rest already owns the VS Code schema parser (`crate::Schema`), and
//! consumers read the generated fact tree; writing the borrowed model there
//! lets consumers read one derived schema instead of hand-writing a copy.

pub mod Fn;

pub mod Protocol_Table;

pub mod Write;
