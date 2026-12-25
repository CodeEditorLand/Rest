//! # CLI::Run::Build::Watch::Reload::TLS: the loopback certificate and acceptor
//!
//! ## Contract
//!
//! - `TLS_Paths(TLSDir) -> (PathBuf, PathBuf)`: the certificate and key files
//!   inside `TLSDir`.
//! - `TLS_Acceptor(TLSDir) -> anyhow::Result<TlsAcceptor>`: builds the TLS
//!   acceptor, generating and saving a self-signed loopback certificate on
//!   first use.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod TLS_Acceptor;

pub mod TLS_Paths;
