//! # Artifact::Server::Candidate: the placements the server tree needs
//!
//! ## Contract
//!
//! - `Excluded::Fn() -> Vec<String>`: reads the `BuiltIn` family's patterns,
//!   stripping a leading `/extensions/`.
//! - `Mirror::Fn(&Layout::RestLayoutRow, &str, bool, Vec<String>) ->
//!   Candidate`: builds a placement whose destination mirrors its source under
//!   the target tree, with `Force` fixed at true.
//! - `Fn::Fn(&Layout::RestLayoutRow) -> Vec<Candidate>`: the declared
//!   placements, in order, with `serve.js` filtered out when the product does
//!   not serve (the destination is compared with `/` separators).
//! - `MUST` derive every destination from the one `Layout` and read the
//!   `BuiltIn` exclusion family rather than a local copy.
//! - Refuses a differently-named destination: `Mirror` takes one relative path
//!   and derives both sides (mechanism: constructor shape).
//!
//! ## Limits
//!
//! - It locates the codicon font and xterm package by checking candidate paths
//!   on disk; when neither exists it falls back to the first path rather than
//!   reporting an error.

/// Extensions this product does not ship.
pub mod Excluded;

/// One placement whose destination mirrors its source.
pub mod Mirror;

/// The declared placements, in order.
pub mod Fn;
