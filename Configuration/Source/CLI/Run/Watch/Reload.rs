//! # CLI::Run::Watch::Reload: the live-reload endpoint
//!
//! ## Contract
//!
//! - `Server { Port, Sender }`: the bound loopback endpoint and its broadcast
//!   channel.
//! - `Fn(Port) -> anyhow::Result<Server>`: binds `127.0.0.1:Port` (port `0`
//!   picks a free port; `Server.Port` carries the bound one), spawns the accept
//!   loop and returns the handle. Each connection answers:
//!   - `GET /events`: `text/event-stream`, one `data: reload` line per
//!     `Broadcast` (and one after a lagged receiver);
//!   - `GET /reload`: sends one reload and answers `ok`;
//!   - anything else: `200` JSON status.
//! - `Server::Url(&self) -> String`: `http://127.0.0.1:<Port>`.
//! - `Server::Broadcast(&self)`: sends one reload to every connected client.
//! - Refuses a bind failure as `Err` (mechanism: `?` on `TcpListener::bind`).
//!
//! ## Limits
//!
//! - No request body is read; the endpoint only serves GETs.
//! - Loopback only, no authentication.

use tokio::{
	io::{AsyncReadExt, AsyncWriteExt},
	net::{TcpListener, TcpStream},
	sync::broadcast,
};

/// The live-reload endpoint.
pub struct Server {
	/// The bound port (the requested port, or the OS-chosen one for `0`).
	pub Port:u16,

	Sender:broadcast::Sender<()>,
}

/// Bind the endpoint and start accepting connections.
///
/// # Errors
///
/// Returns an error when `127.0.0.1:Port` cannot be bound.
pub async fn Fn(Port:u16) -> anyhow::Result<Server> {
	let Listener = TcpListener::bind(("127.0.0.1", Port)).await?;

	let Bound = Listener.local_addr()?.port();

	let (Sender, _) = broadcast::channel::<()>(16);

	let Handle = Sender.clone();

	tokio::spawn(async move {
		loop {
			let Ok((mut Stream, _)) = Listener.accept().await else {
				continue;
			};

			let Sender = Handle.clone();

			tokio::spawn(async move {
				let _ = Serve(&mut Stream, Sender).await;
			});
		}
	});

	Ok(Server { Port:Bound, Sender })
}

impl Server {
	/// The endpoint URL a page's EventSource connects to.
	pub fn Url(&self) -> String { format!("http://127.0.0.1:{}", self.Port) }

	/// Send one reload to every connected client.
	pub fn Broadcast(&self) {
		let _ = self.Sender.send(());
	}
}

/// Serve one HTTP connection: SSE stream, reload trigger or status.
async fn Serve(
	Stream:&mut TcpStream,

	Sender:broadcast::Sender<()>,
) -> std::io::Result<()> {
	let mut Buffer = [0u8; 2048];

	let Read = Stream.read(&mut Buffer).await?;

	let Request = String::from_utf8_lossy(&Buffer[..Read]);

	let Path = Request
		.lines()
		.next()
		.and_then(|Line| Line.split_whitespace().nth(1))
		.unwrap_or("/");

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

		Stream
			.write_all(
				b"HTTP/1.1 200 OK\r\n\
				  Content-Type: text/plain\r\n\
				  Content-Length: 2\r\n\
				  Connection: close\r\n\r\nok",
			)
			.await?;

		return Ok(());
	}

	let Body = "{\"ok\":true}";

	Stream
		.write_all(
			format!(
				"HTTP/1.1 200 OK\r\n\
				 Content-Type: application/json\r\n\
				 Content-Length: {}\r\n\
				 Connection: close\r\n\r\n{}",
				Body.len(),
				Body
			)
			.as_bytes(),
		)
		.await?;

	Ok(())
}
