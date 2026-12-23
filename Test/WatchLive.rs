//! # Test::WatchLive: the pieces the live `Watch` loop is built from
//!
//! ## Contract
//!
//! - `inject_patches_html_once_and_replaces_the_port`: `Inject::Fn_File`
//!   inserts one marked reload script before `</body>`, a second call with the
//!   same port leaves the bytes unchanged, and a call with another port
//!   replaces the block in place.
//! - `reload_broadcasts_one_event_to_an_sse_client`: `Reload::Fn(0)` binds a
//!   free port; a `GET /events` client receives the SSE headers and one `data:
//!   reload` line after `Broadcast()`.
//! - `mounted_tls_serves_https_and_persists_certificate`: `Reload::Fn_Mounted_Tls`
//!   writes `dev-server.pem`/`dev-server-key.pem` into its TLS directory,
//!   reports an `https://` URL, and answers a TLS client that trusts the
//!   written certificate.
//! - `live_payload_dir_overrides_the_embedded_program`: with `RestPayloadDir`
//!   holding `Program/Payload/WebViewPolyfills.js`, `Payload::Entries()`
//!   carries that text; after the variable is cleared the embedded program
//!   returns.
//! - `classify_maps_each_owner`: `Classify` maps a pinned Editor `.ts` to
//!   `Vscode`, a Rewrite `.ts` to `Rewrite`, a Rest compiler source to `Rest`,
//!   a Mountain `.rs` to `Rust` and a package `Source` file to `Package`, while
//!   Mountain files under `Target`, `node_modules`, `Documentation` or
//!   `Configuration/Generated` (its `Water` and `Rest` trees included) are
//!   ignored regardless of the host's path separator.
//! - `watch_parses_live_and_single_root_forms`: `Watch --Live --Port 0` and a
//!   bare `Watch` parse with no `Input`/`Output`; `--Input`/`--Output` still
//!   parse the single-root form.
//!
//! ## Limits
//!
//! - The reload probe uses one SSE client and one broadcast; it does not
//!   exercise reconnection.
//! - The classify probe uses a scratch Land layout, not the real workspace.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::time::Duration;

use clap::Parser;
use LibraryRest::{
	CLI::{
		Root as CliRoot,
		Run::Watch::{Inject, Mount, Pipeline, Reload, Root as WatchRoot},
	},
	Rewrite,
};

/// The injected block is added once and a changed port replaces it in place.
#[test]
fn inject_patches_html_once_and_replaces_the_port() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Page = Directory.path().join("index.html");

	std::fs::write(&Page, "<html><body><h1>x</h1></body></html>")
		.expect("write");

	assert!(Inject::Fn_File(&Page, 35729), "first patch changes the file");

	let First = std::fs::read_to_string(&Page).expect("read");

	assert!(
		First.contains(Inject::Marker_Begin)
			&& First.contains("35729/events")
			&& First.contains("</body>"),
		"the script is injected before the body end: {First}"
	);

	assert!(
		!Inject::Fn_File(&Page, 35729),
		"a second patch with the same port is a no-op"
	);

	assert!(Inject::Fn_File(&Page, 40000), "a new port replaces the block");

	let Second = std::fs::read_to_string(&Page).expect("read");

	assert!(
		Second.contains("40000/events") && !Second.contains("35729/events"),
		"the block names the new port only: {Second}"
	);

	assert_eq!(
		Second.matches(Inject::Marker_Begin).count(),
		1,
		"exactly one marked block remains"
	);
}

/// `Fn_Mounted_Tls` serves HTTPS with the persisted loopback certificate.
#[tokio::test]
async fn mounted_tls_serves_https_and_persists_certificate() {
	let Dir = tempfile::tempdir().expect("temp dir");

	let Server = Reload::Fn_Mounted_Tls(
		0,
		Vec::new(),
		std::sync::Arc::new(std::sync::Mutex::new(Reload::State::default())),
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

/// One broadcast reaches a connected SSE client as one `data: reload` line.
#[tokio::test]
async fn reload_broadcasts_one_event_to_an_sse_client() {
	let Server = Reload::Fn(0).await.expect("bind a free port");

	let Mut_Stream = tokio::net::TcpStream::connect(("127.0.0.1", Server.Port))
		.await
		.expect("connect");

	let (mut Reader, mut Writer) = Mut_Stream.into_split();

	use tokio::io::{AsyncReadExt, AsyncWriteExt};

	Writer
		.write_all(b"GET /events HTTP/1.1\r\nHost: localhost\r\n\r\n")
		.await
		.expect("write request");

	let mut Head = vec![0u8; 512];

	let Read =
		tokio::time::timeout(Duration::from_secs(2), Reader.read(&mut Head))
			.await
			.expect("headers arrive")
			.expect("read headers");

	let Head_Text = String::from_utf8_lossy(&Head[..Read]);

	assert!(
		Head_Text.contains("text/event-stream"),
		"SSE content type: {Head_Text}"
	);

	Server.Broadcast();

	let mut Event = vec![0u8; 256];

	let Read =
		tokio::time::timeout(Duration::from_secs(2), Reader.read(&mut Event))
			.await
			.expect("event arrives")
			.expect("read event");

	let Event_Text = String::from_utf8_lossy(&Event[..Read]);

	assert!(Event_Text.contains("data: reload"), "reload event: {Event_Text}");
}

/// The live payload directory overrides the embedded program and clears back.
#[test]
fn live_payload_dir_overrides_the_embedded_program() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Payload = Directory
		.path()
		.join("Program")
		.join("Payload")
		.join("WebViewPolyfills.js");

	std::fs::create_dir_all(Payload.parent().expect("parent")).expect("mkdir");

	std::fs::write(&Payload, "console.log('live payload');\n").expect("write");

	let Polyfill = Directory.path().join("Polyfill").join("Telemetry.js");

	std::fs::create_dir_all(Polyfill.parent().expect("parent")).expect("mkdir");

	std::fs::write(&Polyfill, "console.log('live polyfill');\n")
		.expect("write");

	let Previous = std::env::var("RestPayloadDir").ok();

	// SAFETY: this test is the only writer of the variable in its process.
	unsafe {
		std::env::set_var("RestPayloadDir", Directory.path());
	}

	let Entries = Rewrite::Payload::Entries();

	assert_eq!(
		Entries
			.iter()
			.find(|Each| Each.Name == "WebViewPolyfills")
			.expect("entry exists")
			.Program
			.as_ref(),
		"console.log('live payload');\n",
		"the live file is used"
	);

	assert_eq!(
		Entries
			.iter()
			.find(|Each| Each.Name == "PolyfillTelemetry")
			.expect("polyfill entry exists")
			.Program
			.as_ref(),
		"console.log('live polyfill');\n",
		"the live polyfill bundle is read from the payload dir"
	);

	match &Previous {
		Some(Value) => unsafe { std::env::set_var("RestPayloadDir", Value) },

		None => unsafe { std::env::remove_var("RestPayloadDir") },
	}

	let Embedded = Rewrite::Payload::Entries();

	assert!(
		Embedded
			.iter()
			.find(|Each| Each.Name == "WebViewPolyfills")
			.expect("entry exists")
			.Program
			.as_ref()
			!= "console.log('live payload');\n",
		"the embedded program returns when the live dir is unset"
	);

	assert_eq!(
		Embedded
			.iter()
			.find(|Each| Each.Name == "PolyfillTelemetry")
			.expect("polyfill entry exists")
			.Program
			.as_ref(),
		"",
		"polyfills are not embedded; a missing payload dir leaves them empty"
	);
}

/// Each changed path maps to the owner that knows how to rebuild it.
#[test]
fn classify_maps_each_owner() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Land = Directory.path();

	let Write = |Relative:&str, Text:&str| {
		let At = Land.join(Relative);

		std::fs::create_dir_all(At.parent().expect("parent")).expect("mkdir");

		std::fs::write(&At, Text).expect("write");

		At
	};

	Write(
		"Element/Demo/package.json",
		"{\"name\":\"@codeeditorland/demo\",\"scripts\":{\"prepublishOnly\":\"true\"}}",
	);

	let Source = Write("Element/Demo/Source/a.ts", "export const A = 1;\n");

	let Vscode = Write(
		"Dependency/Microsoft/Dependency/Editor/src/vs/a.ts",
		"export const B = 1;\n",
	);

	let Rewrite_File = Write(
		"Element/Rest/Configuration/Source/Rewrite/Polyfill/X.ts",
		"export {};\n",
	);

	let Rest_File = Write(
		"Element/Rest/Configuration/Source/Compiler/Run.rs",
		"fn main() {}\n",
	);

	let Rust =
		Write("Element/Mountain/Configuration/Source/a.rs", "fn main() {}\n");

	let Ignored = [
		Write("Element/Mountain/Target/generated.rs", "fn main() {}\n"),
		Write("Element/Mountain/node_modules/pkg/a.rs", "fn main() {}\n"),
		Write("Element/Mountain/Documentation/a.rs", "fn main() {}\n"),
		Write(
			"Element/Mountain/Configuration/Generated/Water/a.rs",
			"fn main() {}\n",
		),
		Write(
			"Element/Mountain/Configuration/Generated/Rest/a.rs",
			"fn main() {}\n",
		),
	];

	let Packages = WatchRoot::Packages(Land);

	assert_eq!(Packages.len(), 1, "one package with prepublishOnly");

	assert!(
		matches!(
			Pipeline::Classify(Land, &Packages, &Vscode),
			Some(Pipeline::Kind::Vscode(_))
		),
		"Editor src .ts is Vscode"
	);

	assert!(
		matches!(
			Pipeline::Classify(Land, &Packages, &Rewrite_File),
			Some(Pipeline::Kind::Rewrite(_))
		),
		"Rewrite .ts is Rewrite"
	);

	assert!(
		matches!(
			Pipeline::Classify(Land, &Packages, &Rest_File),
			Some(Pipeline::Kind::Rest(_))
		),
		"Rest compiler source is Rest"
	);

	assert!(
		matches!(
			Pipeline::Classify(Land, &Packages, &Rust),
			Some(Pipeline::Kind::Rust)
		),
		"Mountain .rs is Rust"
	);

	for Path in &Ignored {
		assert!(
			Pipeline::Classify(Land, &Packages, Path).is_none(),
			"ignored Mountain subtree: {}",
			Path.display()
		);
	}

	assert!(
		matches!(
			Pipeline::Classify(Land, &Packages, &Source),

			Some(Pipeline::Kind::Package(Name)) if Name == "@codeeditorland/demo"
		),
		"package Source is Package"
	);
}

/// Both the live and single-root forms parse.
#[test]
fn watch_parses_live_and_single_root_forms() {
	let Live = CliRoot::Struct::try_parse_from([
		"Rest",
		"Watch",
		"--Live",
		"--Port",
		"0",
		"--Variant",
		"Mountain",
	])
	.expect("`Watch --Live` parses");

	match Live.Verb {
		Some(LibraryRest::CLI::Verb::Enum::Watch {
			Input,
			Output,
			Live,
			Port,
			Variant,
			..
		}) => {
			assert!(
				Input.is_none() && Output.is_none(),
				"no roots in live mode"
			);

			assert!(Live, "live flag set");

			assert_eq!(Port, Some(0));

			assert_eq!(Variant.as_deref(), Some("Mountain"));
		},

		_ => panic!("expected Watch verb"),
	}

	let Single = CliRoot::Struct::try_parse_from([
		"Rest", "Watch", "--Input", "in", "--Output", "out",
	])
	.expect("single-root `Watch` parses");

	match Single.Verb {
		Some(LibraryRest::CLI::Verb::Enum::Watch {
			Input,
			Output,
			Live,
			..
		}) => {
			assert_eq!(Input.as_deref(), Some("in"));

			assert_eq!(Output.as_deref(), Some("out"));

			assert!(!Live);
		},

		_ => panic!("expected Watch verb"),
	}
}

/// The mount table comes from `Store::Host_Entry` and maps URLs to the
/// working tree, refusing misses and traversal.
#[test]
fn mount_resolves_urls_from_host_entry() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Land = Directory.path();

	let Write = |Relative:&str, Text:&str| {
		let At = Land.join(Relative);

		std::fs::create_dir_all(At.parent().expect("parent")).expect("mkdir");

		std::fs::write(&At, Text).expect("write");
	};

	Write("Element/Sky/Target/index.html", "<html><body></body></html>");

	Write(
		"Element/Rest/Target/Microsoft/VSCode/out/vs/x.js",
		"export const X = 1;\n",
	);

	Write(
		"Element/Rest/Target/Microsoft/VSCode/extensions.manifest.json",
		"{\"count\":0,\"extensions\":[]}",
	);

	Write(
		"Element/Rest/Target/Microsoft/VSCode/node_modules/pkg/index.js",
		"export {};\n",
	);

	Write("Element/Rest/Target/Microsoft/VSCode/x.js", "outside\n");

	let Outside = Land.join("outside.js");

	std::fs::write(&Outside, "outside\n").expect("write");

	let Mounts = Mount::Table(Land);

	let Root = Mount::Resolve(&Mounts, "/").expect("/ resolves to index.html");

	assert!(
		Root.ends_with("Element/Sky/Target/index.html"),
		"root path: {}",
		Root.display()
	);

	let Module = Mount::Resolve(&Mounts, "/Static/Application/vs/x.js?cache=1")
		.expect("asset resolves");

	assert!(
		Module.ends_with("Element/Rest/Target/Microsoft/VSCode/out/vs/x.js"),
		"asset path: {}",
		Module.display()
	);

	let Manifest = Mount::Resolve(&Mounts, "/Static/extensions.manifest.json")
		.expect("builtin manifest resolves");

	assert!(
		Manifest.ends_with(
			"Element/Rest/Target/Microsoft/VSCode/extensions.manifest.json"
		),
		"manifest path: {}",
		Manifest.display()
	);

	let Addon = Mount::Resolve(&Mounts, "/Static/node_modules/pkg/index.js")
		.expect("node_modules alias resolves");

	assert!(
		Addon.ends_with(
			"Element/Rest/Target/Microsoft/VSCode/node_modules/pkg/index.js"
		),
		"node_modules path: {}",
		Addon.display()
	);

	let Out = Mount::Resolve(&Mounts, "/Static/Application/out/vs/x.js")
		.expect("out/ prefix resolves");

	assert!(
		Out.ends_with("Element/Rest/Target/Microsoft/VSCode/out/vs/x.js"),
		"out path: {}",
		Out.display()
	);

	assert!(
		Mount::Resolve(&Mounts, "/nope.js").is_none(),
		"a miss is None (no HTML fallback)"
	);

	assert!(
		Mount::Resolve(&Mounts, "/Static/Application/vs/../../x.js").is_none(),
		"traversal is refused"
	);

	assert!(
		Mount::Resolve(&Mounts, "/Static/Application/vs/..\\..\\x.js")
			.is_none(),
		"backslash traversal is refused"
	);

	let Escaping = format!(
		"/Static/Application/vs//{}",
		Outside.to_string_lossy().replace('\\', "/")
	);

	assert!(
		Mount::Resolve(&Mounts, &Escaping).is_none(),
		"a rooted path after the mount is refused"
	);
}

/// The mounted server serves the app and its assets, injects the reload
/// client into HTML, answers `/_dev/state` and 404s a miss as JSON.
#[tokio::test]
async fn dev_server_serves_app_assets_state_and_404() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Land = Directory.path();

	let Write = |Relative:&str, Text:&str| {
		let At = Land.join(Relative);

		std::fs::create_dir_all(At.parent().expect("parent")).expect("mkdir");

		std::fs::write(&At, Text).expect("write");
	};

	Write("Element/Sky/Target/index.html", "<html><body>hi</body></html>");

	Write(
		"Element/Rest/Target/Microsoft/VSCode/out/vs/x.js",
		"export const X = 1;\n",
	);

	let State = std::sync::Arc::new(std::sync::Mutex::new(Reload::State {
		Root:String::from("fixture"),

		Packages:1,

		..Reload::State::default()
	}));

	let Server =
		Reload::Fn_Mounted(0, Mount::Table(Land), State).await.expect("bind");

	let Get = |Path:&'static str| {
		let Port = Server.Port;

		async move {
			use tokio::io::{AsyncReadExt, AsyncWriteExt};

			let mut Stream =
				tokio::net::TcpStream::connect(("127.0.0.1", Port))
					.await
					.expect("connect");

			Stream
				.write_all(
					format!("GET {Path} HTTP/1.1\r\nHost: localhost\r\n\r\n")
						.as_bytes(),
				)
				.await
				.expect("write");

			let mut Response = String::new();

			tokio::time::timeout(
				Duration::from_secs(2),
				Stream.read_to_string(&mut Response),
			)
			.await
			.expect("response arrives")
			.expect("read response");

			Response
		}
	};

	let Root = Get("/").await;

	assert!(Root.starts_with("HTTP/1.1 200 OK"), "root: {Root}");

	assert!(Root.contains("__LAND_LIVE_RELOAD_BEGIN__"), "reload injected");

	assert!(Root.contains("Cache-Control: no-store"), "no-store");

	let Asset = Get("/Static/Application/vs/x.js").await;

	assert!(
		Asset.starts_with("HTTP/1.1 200 OK")
			&& Asset.contains("application/javascript")
			&& Asset.contains("export const X = 1;"),
		"asset: {Asset}"
	);

	let State = Get("/_dev/state").await;

	assert!(
		State.starts_with("HTTP/1.1 200 OK")
			&& State.contains("\"packages\":1"),
		"state: {State}"
	);

	let Miss = Get("/nope.js").await;

	assert!(
		Miss.starts_with("HTTP/1.1 404 Not Found")
			&& Miss.contains("\"error\":\"not found\""),
		"miss: {Miss}"
	);
}
