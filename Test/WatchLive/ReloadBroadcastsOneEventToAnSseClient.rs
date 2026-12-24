use std::time::Duration;

use clap::Parser;

use LibraryRest::CLI::Parser::Root as CliRoot;
use LibraryRest::CLI::Run::Build::Watch::Inject;
use LibraryRest::CLI::Run::Build::Watch::Mount;
use LibraryRest::CLI::Run::Build::Watch::Pipeline;
use LibraryRest::CLI::Run::Build::Watch::Reload;
use LibraryRest::CLI::Run::Build::Watch::Root as WatchRoot;
use LibraryRest::Rewrite;

/// One broadcast reaches a connected SSE client as one `data: reload` line.
#[tokio::test]
pub async fn Fn() {
	let Server = Reload::Listen::Fn::Fn(0).await.expect("bind a free port");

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
