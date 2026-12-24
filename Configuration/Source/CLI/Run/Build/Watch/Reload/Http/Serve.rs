//! # CLI::Run::Build::Watch::Reload::Http::Serve: serve one HTTP connection
//!
//! ## Contract
//!
//! - `Fn(<Stream>, <Port>, <Sender>, <Mounts>, <State>)`: serves `/events` as
//!   an SSE stream, `/reload` as one reload, `/_dev/state` as JSON, and any
//!   other GET/HEAD path through `Mount::Resolve` with the reload client
//!   injected into HTML; a miss is a 404 JSON.
//!
//! ## Limits
//!
//! - No range requests, no compression, no directory listing.
//! - A non-GET/HEAD method is refused with 405.

use std::sync::{Arc, Mutex};

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::sync::broadcast;

use super::Mime;
use super::Respond;
use super::super::Session::State::Struct as State;
use crate::CLI::Run::Build::Watch::Inject::Patch_Text;
use crate::CLI::Run::Build::Watch::Mount::Struct as Mount_Entry;
use crate::CLI::Run::Build::Watch::Mount::Resolve;

/// Serve one HTTP connection: SSE stream, reload trigger, state or a mounted
/// file.
pub(super) async fn Fn<S:AsyncRead + AsyncWrite + Unpin>(
	Stream:&mut S,

	Port:u16,

	Sender:broadcast::Sender<()>,

	Mounts:&[Mount_Entry],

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

		return Respond::Fn(Stream, 200, "text/plain", b"ok").await;
	}

	if Path.starts_with("/_dev/state") {
		let Body = match State.lock() {
			Ok(State) => State.Json(),

			Err(_) => String::from("{}"),
		};

		return Respond::Fn(
			Stream,
			200,
			"application/json; charset=utf-8",
			Body.as_bytes(),
		)
		.await;
	}

	if Method != "GET" && Method != "HEAD" {
		return Respond::Fn(
			Stream,
			405,
			"application/json; charset=utf-8",
			b"{\"error\":\"method not allowed\"}",
		)
		.await;
	}

	let Some(File) = Resolve::Fn(Mounts, Path) else {
		return Respond::Fn(
			Stream,
			404,
			"application/json; charset=utf-8",
			serde_json::json!({"error":"not found","path":Path})
				.to_string()
				.as_bytes(),
		)
		.await;
	};

	let Content_Type = Mime::Fn(&File);

	let Body:Vec<u8> = match Content_Type.starts_with("text/html") {
		true => {
			let Ok(Text) = std::fs::read_to_string(&File) else {
				return Respond::Fn(
					Stream,
					404,
					"application/json",
					b"{\"error\":\"unreadable\"}",
				)
				.await;
			};

			Patch_Text::Fn(&Text, Port).into_bytes()
		},

		false => {
			let Ok(Bytes) = std::fs::read(&File) else {
				return Respond::Fn(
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

	Respond::Fn(Stream, 200, Content_Type, Body).await
}
