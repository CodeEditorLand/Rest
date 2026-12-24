//! # CLI::Run::Build::Watch::Reload::Tls::Tls_Paths: the certificate and key files
//!
//! ## Contract
//!
//! - `Fn(<TlsDir>) -> (PathBuf, PathBuf)`: the Sky dev-server pair
//!   (`dev-server.pem` + `dev-server-key.pem`) when present, else the generic
//!   names (`cert.pem` + `key.pem`), else the dev-server pair.
//!
//! ## Limits
//!
//! - It does not create the files; `Tls_Acceptor` does.

use std::path::{Path, PathBuf};

/// The certificate and key files inside `TlsDir`: the Sky dev-server pair
/// when present, else the generic names.
pub(super) fn Fn(TlsDir:&Path) -> (PathBuf, PathBuf) {
	let Dev =
		(TlsDir.join("dev-server.pem"), TlsDir.join("dev-server-key.pem"));

	if Dev.0.is_file() && Dev.1.is_file() {
		return Dev;
	}

	let Generic = (TlsDir.join("cert.pem"), TlsDir.join("key.pem"));

	if Generic.0.is_file() && Generic.1.is_file() {
		return Generic;
	}

	Dev
}
