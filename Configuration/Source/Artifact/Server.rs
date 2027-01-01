//! # Artifact::Server: the tree the node server serves
//!
//! ## Contract
//!
//! - `Fn::Fn(&Layout::RestLayoutRow) -> Result<()>`: realises the declared
//!   server placements in order, prints each outcome, and returns an error when
//!   any candidate did not realise.
//! - `Candidate::Fn::Fn(&Layout::RestLayoutRow) -> Vec<Candidate>`: the
//!   declared placements - built-in extensions, `product.json`, `package.json`,
//!   `resources/server`, the codicon font, `xterm` under `node_modules.asar/`,
//!   and `serve.js` - with `serve.js` filtered out when the product does not
//!   serve.
//! - `MUST` derive every destination from the one `Layout`.
//! - Refuses a candidate reported as missing, conflicting or refused
//!   (mechanism: `anyhow::Result` and `anyhow::bail!`).
//!
//! ## Limits
//!
//! - Built-in extension sources are copied as-is; their `src/` TypeScript is
//!   not compiled into `dist/`, so language features that need a build do not
//!   activate.
//! - Placement is not transactional: candidates before the failure stay on
//!   disk.
//!
//! Schema index: `Server` declares the operation and its one child,
//! `Candidate`.

/// The placements the server tree needs.
pub mod Candidate;

/// Realise the server tree's placements, in order.
pub mod Fn;
