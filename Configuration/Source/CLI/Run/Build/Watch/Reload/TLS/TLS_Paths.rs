//! # CLI::Run::Build::Watch::Reload::TLS::TLS_Paths: the certificate and key files
//!
//! ## Contract
//!
//! - `Fn(<TLSDir>) -> (PathBuf, PathBuf)`: the Sky dev-server pair
//!   (`dev-server.pem` + `dev-server-key.pem`) when present, else the generic
//!   names (`cert.pem` + `key.pem`), else the dev-server pair.
//!
//! ## Limits
//!
//! - It does not create the files; `TLS_Acceptor` does.

/// The certificate and key files inside `TLSDir`: the Sky dev-server pair
/// when present, else the generic names.
pub(super) fn Fn(TLSDir:&Path) -> (PathBuf, PathBuf) {

	let Dev =
		(TLSDir.join("dev-server.pem"), TLSDir.join("dev-server-key.pem"));

	if Dev.0.is_file() && Dev.1.is_file() {
		return Dev;
	}

	let Generic = (TLSDir.join("cert.pem"), TLSDir.join("key.pem"));

	if Generic.0.is_file() && Generic.1.is_file() {
		return Generic;
	}

	Dev
}

use std::path::{Path, PathBuf};
