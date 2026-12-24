//! # CLI::Run::Build::Watch::Reload::Tls::Tls_Acceptor: build the TLS acceptor
//!
//! ## Contract
//!
//! - `Fn(<TlsDir>) -> anyhow::Result<TlsAcceptor>`: builds the TLS acceptor
//!   from `TlsDir`, generating and saving a self-signed loopback certificate
//!   on first use.
//!
//! ## Limits
//!
//! - The certificate is self-signed for `localhost` and `127.0.0.1` only.

/// Build the TLS acceptor from `TlsDir`, generating and saving a self-signed
/// loopback certificate on first use.
pub(crate) fn Fn(TlsDir:&Path) -> anyhow::Result<TlsAcceptor> {
	let (Cert_Path, Key_Path) = Tls_Paths::Fn(TlsDir);

	let (Cert_Pem, Key_Pem) = match (Cert_Path.is_file(), Key_Path.is_file()) {
		(true, true) => {
			(
				std::fs::read_to_string(&Cert_Path)?,
				std::fs::read_to_string(&Key_Path)?,
			)
		},

		_ => {
			let Key = rcgen::KeyPair::generate()?;

			let Params = rcgen::CertificateParams::new(vec![
				String::from("localhost"),
				String::from("127.0.0.1"),
			])?;

			let Cert = Params.self_signed(&Key)?;

			let Cert_Pem = Cert.pem();

			let Key_Pem = Key.serialize_pem();

			std::fs::create_dir_all(TlsDir)?;

			std::fs::write(&Cert_Path, &Cert_Pem)?;

			std::fs::write(&Key_Path, &Key_Pem)?;

			(Cert_Pem, Key_Pem)
		},
	};

	let Cert_Block = pem::parse(&Cert_Pem)
		.map_err(|Each| anyhow::anyhow!("cert.pem: {Each}"))?;

	let Key_Block = pem::parse(&Key_Pem)
		.map_err(|Each| anyhow::anyhow!("key.pem: {Each}"))?;

	let Cert_Der = CertificateDer::from(Cert_Block.contents().to_vec());

	let Key_Der = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(
		Key_Block.contents().to_vec(),
	));

	let mut Config = ServerConfig::builder_with_provider(Arc::new(
		rustls::crypto::aws_lc_rs::default_provider(),
	))
	.with_safe_default_protocol_versions()?
	.with_no_client_auth()
	.with_single_cert(vec![Cert_Der], Key_Der)?;

	Config.alpn_protocols = vec![b"http/1.1".to_vec()];

	Ok(TlsAcceptor::from(Arc::new(Config)))
}

use std::path::Path;
use std::sync::Arc;

use rustls::ServerConfig;
use rustls_pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use tokio_rustls::TlsAcceptor;

use super::Tls_Paths;
