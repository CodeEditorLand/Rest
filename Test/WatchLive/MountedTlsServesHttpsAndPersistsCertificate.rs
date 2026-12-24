use std::time::Duration;

use clap::Parser;

use LibraryRest::CLI::Parser::Root as CliRoot;
use LibraryRest::CLI::Run::Build::Watch::Inject;
use LibraryRest::CLI::Run::Build::Watch::Mount;
use LibraryRest::CLI::Run::Build::Watch::Pipeline;
use LibraryRest::CLI::Run::Build::Watch::Reload;
use LibraryRest::CLI::Run::Build::Watch::Root as WatchRoot;
use LibraryRest::Rewrite;

/// `Fn_Mounted_Tls` serves HTTPS with the persisted loopback certificate.
#[tokio::test]
pub async fn Fn() {
	let Dir = tempfile::tempdir().expect("temp dir");

	let Server = Reload::Listen::Fn_Mounted_Tls::Fn(
		0,
		Vec::new(),
		std::sync::Arc::new(std::sync::Mutex::new(Reload::Session::State::Struct::default())),
		Dir.path(),
	)
	.await
	.expect("bind tls");

	assert!(
		Server.Url().starts_with("https://127.0.0.1:"),
		"url is https: {}",
		Server.Url()
	);

	let Cert_Path = Dir.path().join("dev-server.pem");

	assert!(
		Cert_Path.is_file() && Dir.path().join("dev-server-key.pem").is_file(),
		"certificate and key are written"
	);

	let Cert_Pem = std::fs::read_to_string(&Cert_Path).expect("read cert");

	let Cert_Block = pem::parse(&Cert_Pem).expect("parse cert");

	let mut Roots = rustls::RootCertStore::empty();

	Roots
		.add(rustls_pki_types::CertificateDer::from(
			Cert_Block.contents().to_vec(),
		))
		.expect("trust generated cert");

	let Connector = tokio_rustls::TlsConnector::from(std::sync::Arc::new(
		rustls::ClientConfig::builder_with_provider(std::sync::Arc::new(
			rustls::crypto::aws_lc_rs::default_provider(),
		))
		.with_safe_default_protocol_versions()
		.expect("protocol versions")
		.with_root_certificates(Roots)
		.with_no_client_auth(),
	));

	let Stream = tokio::net::TcpStream::connect(("127.0.0.1", Server.Port))
		.await
		.expect("connect");

	let mut Tls = Connector
		.connect(
			rustls_pki_types::ServerName::try_from("localhost")
				.expect("server name")
				.to_owned(),
			Stream,
		)
		.await
		.expect("tls handshake");

	use tokio::io::{AsyncReadExt, AsyncWriteExt};

	Tls.write_all(b"GET /reload HTTP/1.1\r\nHost: localhost\r\n\r\n")
		.await
		.expect("write request");

	let mut Buffer = vec![0u8; 512];

	let Read =
		tokio::time::timeout(Duration::from_secs(2), Tls.read(&mut Buffer))
			.await
			.expect("response arrives")
			.expect("read response");

	let Text = String::from_utf8_lossy(&Buffer[..Read]);

	assert!(Text.contains("200 OK"), "https response: {Text}");
}
