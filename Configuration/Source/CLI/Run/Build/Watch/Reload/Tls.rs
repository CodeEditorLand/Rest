//! # CLI::Run::Build::Watch::Reload::Tls: the loopback certificate and acceptor
//!
//! ## Contract
//!
//! - `Tls_Paths(TlsDir) -> (PathBuf, PathBuf)`: the certificate and key files
//!   inside `TlsDir`.
//! - `Tls_Acceptor(TlsDir) -> anyhow::Result<TlsAcceptor>`: builds the TLS
//!   acceptor, generating and saving a self-signed loopback certificate on
//!   first use.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Tls_Acceptor;

pub mod Tls_Paths;
