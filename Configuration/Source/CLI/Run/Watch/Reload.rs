//! # CLI::Run::Watch::Reload: the live dev server (static tree + SSE + state)
//!
//! ## Contract
//!
//! - `State`: the shared dev-session record (`Root`, `Payload`, `Packages`,
//!   `Last`, `Error`, `Reloads`) served at `/_dev/state`.
//! - `Server { Port, Sender, Mounts, State, Tls }`: the bound loopback
//!   endpoint; `Tls` records whether it speaks HTTPS.
//! - `Fn(Port) -> anyhow::Result<Server>`: binds `127.0.0.1:Port` (port `0`
//!   picks a free port; `Server.Port` carries the bound one) with an empty
//!   mount table - the SSE + reload endpoint alone (plain HTTP, tests).
//! - `Fn_Mounted(Port, Mounts, State) -> anyhow::Result<Server>`: the same with
//!   the working-tree mount table (`Mount::Table`) - serves the app and its
//!   assets from disk over plain HTTP.
//! - `Fn_Mounted_Tls(Port, Mounts, State, TlsDir) -> anyhow::Result<Server>`:
//!   the same over HTTPS. A loopback certificate (`localhost`, `127.0.0.1`) is
//!   loaded from `TlsDir/dev-server.pem` + `dev-server-key.pem` (or
//!   `TlsDir/cert.pem` + `key.pem`) when present, else generated with `rcgen`
//!   and written to `TlsDir/dev-server.pem` + `dev-server-key.pem` so it
//!   persists and can be staged/trusted once.
//! - Requests:
//!   - `GET /events`: `text/event-stream`, one `data: reload` line per
//!     `Broadcast` (and one after a lagged receiver);
//!   - `GET /reload`: sends one reload and answers `ok`;
//!   - `GET /_dev/state`: the session record as JSON;
//!   - anything else: resolved through `Mount::Resolve`; `.html` is served with
//!     the reload client injected on the fly (`Inject::Patch_Text`), every file
//!     with `Cache-Control: no-store`, `Access-Control-Allow-Origin: *` and
//!     `Cross-Origin-Resource-Policy: cross-origin`; a miss is a `404` JSON
//!     (never an HTML fallback).
//! - Refuses a bind failure as `Err`; refuses a non-GET/HEAD method with `405`.
//! - `Server::Url(&self) -> String`: `https://127.0.0.1:<Port>` for the TLS server,
//!   `http://127.0.0.1:<Port>` otherwise.
//! - `Server::Broadcast(&self)`: sends one reload to every connected client and
//!   counts it in `State.Reloads`.
//! - `Server::Record(&self, Last, Error)`: updates the session record.
//!
//! ## Limits
//!
//! - No range requests, no compression, no directory listing.
//! - Loopback only, no authentication.
//! - The certificate is self-signed: a webview must accept the loopback trust
//!   (Wry's navigation delegate does for `localhost`/`127.0.0.1`).

use std::{
	path::{Path, PathBuf},
	sync::{Arc, Mutex},
};

use rustls::ServerConfig;

use rustls_pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};

use tokio::{
	io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt},
	net::TcpListener,
	sync::broadcast,
};

use tokio_rustls::TlsAcceptor;

use super::{Inject, Mount};

/// The dev-session record served at `/_dev/state`.
#[derive(Clone, Default)]
pub struct State {

	/// The Land root the session watches.
	pub Root:String,

	/// The live payload directory (`RestPayloadDir`).
	pub Payload:String,

	/// The number of turbo packages watched.
	pub Packages:usize,

	/// The last successful action.
	pub Last:String,

	/// The last failed action, when the last batch failed.
	pub Error:Option<String>,

	/// How many reloads were broadcast.
	pub Reloads:u64,
}

impl State {

	/// The JSON document `/_dev/state` returns.
	pub fn Json(&self) -> String {
		serde_json::json!({
			"error": self.Error,
			"last": self.Last,
			"packages": self.Packages,
			"payload": self.Payload,
			"reloads": self.Reloads,
			"root": self.Root,
		})
		.to_string()
	}
}

/// The live dev server.
pub struct Server {

	/// The bound port (the requested port, or the OS-chosen one for `0`).
	pub Port:u16,

	Sender:broadcast::Sender<()>,

	Mounts:Arc<Vec<Mount::Entry>>,

	State:Arc<Mutex<State>>,

	/// Whether the listener speaks HTTPS.
	pub Tls:bool,
}

/// Bind the endpoint with no mounted tree (SSE + reload only).
///
/// # Errors
///
/// Returns an error when `127.0.0.1:Port` cannot be bound.
pub async fn Fn(Port:u16) -> anyhow::Result<Server> {

	Fn_Mounted(Port, Vec::new(), Arc::new(Mutex::new(State::default()))).await
}

/// Bind the endpoint and serve `Mounts` from disk over plain HTTP.
///
/// # Errors
///
/// Returns an error when `127.0.0.1:Port` cannot be bound.
pub async fn Fn_Mounted(
	Port:u16,

	Mounts:Vec<Mount::Entry>,

	State:Arc<Mutex<State>>,
) -> anyhow::Result<Server> {

	Bind(Port, Mounts, State, None).await
}

/// Bind the endpoint and serve `Mounts` from disk over HTTPS with the
/// loopback certificate persisted in `TlsDir`.
///
/// # Errors
///
/// Returns an error when `127.0.0.1:Port` cannot be bound, the certificate
/// cannot be generated/read, or the TLS config cannot be built.
pub async fn Fn_Mounted_Tls(
	Port:u16,

	Mounts:Vec<Mount::Entry>,

	State:Arc<Mutex<State>>,

	TlsDir:&Path,
) -> anyhow::Result<Server> {

	Bind(Port, Mounts, State, Some(Tls_Acceptor(TlsDir)?)).await
}

/// The certificate and key files inside `TlsDir`: the Sky dev-server pair
/// when present, else the generic names.
fn Tls_Paths(TlsDir:&Path) -> (PathBuf, PathBuf) {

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

/// Build the TLS acceptor from `TlsDir`, generating and saving a self-signed
/// loopback certificate on first use.
fn Tls_Acceptor(TlsDir:&Path) -> anyhow::Result<TlsAcceptor> {

	let (Cert_Path, Key_Path) = Tls_Paths(TlsDir);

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

/// Bind the loopback listener and serve connections, TLS when an acceptor is
/// given.
async fn Bind(
	Port:u16,

	Mounts:Vec<Mount::Entry>,

	State:Arc<Mutex<State>>,

	Acceptor:Option<TlsAcceptor>,
) -> anyhow::Result<Server> {

	let Listener = TcpListener::bind(("127.0.0.1", Port)).await?;

	let Bound = Listener.local_addr()?.port();

	let (Sender, _) = broadcast::channel::<()>(16);

	let Handle = Sender.clone();

	let Mounted = Arc::new(Mounts);

	let Serve_Mounts = Mounted.clone();

	let Serve_State = State.clone();

	let Tls = Acceptor.is_some();

	tokio::spawn(async move {
		loop {
			let Ok((mut Stream, _)) = Listener.accept().await else {
				continue;
			};

			let Sender = Handle.clone();

			let Mounts = Serve_Mounts.clone();

			let State = Serve_State.clone();

			let Acceptor = Acceptor.clone();

			tokio::spawn(async move {
				match Acceptor {
					Some(Acceptor) => {
						let Ok(mut Tls_Stream) = Acceptor.accept(Stream).await
						else {
							return;
						};

						let _ = Serve(
							&mut Tls_Stream,

							Bound,

							Sender,

							&Mounts,

							&State,
						)
						.await;
					},

					None => {
						let _ =
							Serve(&mut Stream, Bound, Sender, &Mounts, &State)
								.await;
					},
				}
			});
		}
	});

	Ok(Server { Port:Bound, Sender, Mounts:Mounted, State, Tls })
}

impl Server {

	/// The endpoint URL a page's EventSource and the app load from.
	pub fn Url(&self) -> String {
		let Scheme = match self.Tls {
			true => "https",

			false => "http",
		};

		format!("{Scheme}://127.0.0.1:{}", self.Port)
	}

	/// Send one reload to every connected client and count it.
	pub fn Broadcast(&self) {
		let _ = self.Sender.send(());

		if let Ok(mut State) = self.State.lock() {
			State.Reloads += 1;
		}
	}

	/// Update the session record after an action.
	pub fn Record(&self, Last:&str, Error:Option<String>) {
		if let Ok(mut State) = self.State.lock() {
			State.Last = Last.to_string();

			State.Error = Error;
		}
	}

	/// The mounted table (for diagnostics).
	pub fn Mounts(&self) -> &[Mount::Entry] { &self.Mounts }
}

/// Content type by file extension.
fn Mime(Path:&Path) -> &'static str {

	let Extension = Path
		.extension()
		.and_then(|Each| Each.to_str())
		.unwrap_or("")
		.to_ascii_lowercase();

	match Extension.as_str() {
		"js" | "mjs" | "cjs" => "application/javascript; charset=utf-8",

		"css" => "text/css; charset=utf-8",

		"json" | "map" => "application/json; charset=utf-8",

		"html" | "htm" => "text/html; charset=utf-8",

		"svg" => "image/svg+xml",

		"wasm" => "application/wasm",

		"txt" => "text/plain; charset=utf-8",

		"ttf" => "font/ttf",

		"otf" => "font/otf",

		"woff" => "font/woff",

		"woff2" => "font/woff2",

		"eot" => "application/vnd.ms-fontobject",

		"png" => "image/png",

		"jpg" | "jpeg" => "image/jpeg",

		"gif" => "image/gif",

		"webp" => "image/webp",

		"ico" => "image/x-icon",

		_ => "application/octet-stream",
	}
}

/// Write one HTTP response.
async fn Respond<S:AsyncRead + AsyncWrite + Unpin>(
	Stream:&mut S,

	Status:u16,

	Content_Type:&str,

	Body:&[u8],
) -> std::io::Result<()> {

	let Reason = match Status {
		200 => "OK",

		404 => "Not Found",

		405 => "Method Not Allowed",

		_ => "OK",
	};

	Stream
		.write_all(
			format!(
				"HTTP/1.1 {Status} {Reason}\r\n\
		 Content-Type: {Content_Type}\r\n\
		 Content-Length: {}\r\n\
		 Cache-Control: no-store\r\n\
		 Access-Control-Allow-Origin: *\r\n\
		 Cross-Origin-Resource-Policy: cross-origin\r\n\
		 Connection: close\r\n\r\n",
				Body.len()
			)
			.as_bytes(),
		)
		.await?;

	Stream.write_all(Body).await?;

	Stream.flush().await
}

/// Serve one HTTP connection: SSE stream, reload trigger, state or a mounted
/// file.
async fn Serve<S:AsyncRead + AsyncWrite + Unpin>(
	Stream:&mut S,

	Port:u16,

	Sender:broadcast::Sender<()>,

	Mounts:&[Mount::Entry],

	State:&Arc<Mutex<State>>,
) -> std::io::Result<()> {

	let mut Buffer = [0u8; 4096];

	let Read = Stream.read(&mut Buffer).await?;

	let Request = String::from_utf8_lossy(&Buffer[..Read]);

	let mut Line = Request.lines().next().unwrap_or("").split_whitespace();

	let Method = Line.next().unwrap_or("GET");

	let Path = Line.next().unwrap_or("/");

	if Path.starts_with("/events") {
		Stream
			.write_all(
				b"HTTP/1.1 200 OK\r\n\
				  Content-Type: text/event-stream\r\n\
				  Cache-Control: no-store\r\n\
				  Access-Control-Allow-Origin: *\r\n\
				  Connection: keep-alive\r\n\r\n\
				  retry: 500\n\n",
			)
			.await?;

		let mut Receiver = Sender.subscribe();

		loop {
			match Receiver.recv().await {
				Ok(()) => {
					Stream.write_all(b"data: reload\n\n").await?;
				},

				Err(broadcast::error::RecvError::Lagged(_)) => {
					Stream.write_all(b"data: reload\n\n").await?;
				},

				Err(broadcast::error::RecvError::Closed) => break,
			}
		}

		return Ok(());
	}

	if Path.starts_with("/reload") {
		let _ = Sender.send(());

		if let Ok(mut State) = State.lock() {
			State.Reloads += 1;
		}

		return Respond(Stream, 200, "text/plain", b"ok").await;
	}

	if Path.starts_with("/_dev/state") {
		let Body = match State.lock() {
			Ok(State) => State.Json(),

			Err(_) => String::from("{}"),
		};

		return Respond(
			Stream,

			200,

			"application/json; charset=utf-8",

			Body.as_bytes(),
		)
		.await;
	}

	if Method != "GET" && Method != "HEAD" {
		return Respond(
			Stream,

			405,

			"application/json; charset=utf-8",

			b"{\"error\":\"method not allowed\"}",
		)
		.await;
	}

	let Some(File) = Mount::Resolve(Mounts, Path) else {
		return Respond(
			Stream,

			404,

			"application/json; charset=utf-8",

			serde_json::json!({"error":"not found","path":Path})
				.to_string()
				.as_bytes(),
		)
		.await;
	};

	let Content_Type = Mime(&File);

	let Body:Vec<u8> = match Content_Type.starts_with("text/html") {
		true => {
			let Ok(Text) = std::fs::read_to_string(&File) else {
				return Respond(
					Stream,

					404,

					"application/json",

					b"{\"error\":\"unreadable\"}",
				)
				.await;
			};

			Inject::Patch_Text(&Text, Port).into_bytes()
		},

		false => {
			let Ok(Bytes) = std::fs::read(&File) else {
				return Respond(
					Stream,

					404,

					"application/json",

					b"{\"error\":\"unreadable\"}",
				)
				.await;
			};

			Bytes
		},
	};

	let Body = match Method {
		"HEAD" => &[][..],

		_ => &Body[..],
	};

	Respond(Stream, 200, Content_Type, Body).await
}
