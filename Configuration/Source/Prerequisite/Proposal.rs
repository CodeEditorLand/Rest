//! # Prerequisite::Proposal: the API proposal registry
//!
//! ## Contract
//!
//! - `Fn(Directory: &Path, Eol: &str) -> Result<String, Vec<String>>`: reads
//!   `vscode.proposed.<name>.d.ts` entries from `<Directory>` and renders
//!   `extensionsApiProposals.ts` using `<Eol>` as line separator.
//! - `MUST` sort and deduplicate names so two runs of the same tree produce the
//!   same bytes (mechanism: `sort`/`dedup`).
//! - Refuses an unreadable directory or entry, or no proposal declarations, as
//!   `Err(Vec<String>)` (mechanism: `Result`/`match`).
//! - Refuses a file name that does not match `vscode.proposed.<name>.d.ts` with
//!   an alphanumeric `<name>`: it is ignored (mechanism: `Proposal` returning
//!   `None`).
//!
//! ## Limits
//!
//! - Does not read declaration contents; names come from file names only.
//! - Reproduces the base URL verbatim from `Base`; it does not validate the URL
//!   or the emitted TypeScript.
//!
//! Implementation detail: `Base` and `Proposal` are private helpers used only
//! by `Fn`.

pub mod Destination;

pub mod Base;

pub mod Fn;

pub mod Proposal;

pub mod Source;
