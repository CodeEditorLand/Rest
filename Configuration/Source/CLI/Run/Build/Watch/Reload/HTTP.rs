//! # CLI::Run::Build::Watch::Reload::HTTP: bind and serve one HTTP connection
//!
//! ## Contract
//!
//! - `Bind` binds the loopback listener and serves connections, TLS when an
//!   acceptor is given.
//! - `MIME` maps a file extension to a content type.
//! - `Respond` writes one HTTP response.
//! - `Serve` serves one connection: SSE stream, reload trigger, state or a
//!   mounted file.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Bind;

pub mod MIME;

pub mod Respond;

pub mod Serve;
