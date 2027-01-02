//! # Test::WatchLive::DevServerServesAppAssetsStateAnd404: the mounted server serves the app and its assets, injects the reload client into HTML, answers `/_dev/state` and 404s a miss as JSON

/// The mounted server serves the app and its assets, injects the reload
/// client into HTML, answers `/_dev/state` and 404s a miss as JSON.
#[tokio::test]
pub async fn Fn() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Land = Directory.path();

	let Write = |Relative: &str, Text: &str| {
		let At = Land.join(Relative);

		std::fs::create_dir_all(At.parent().expect("parent")).expect("mkdir");

		std::fs::write(&At, Text).expect("write");
	};

	Write("Element/Sky/Target/index.html", "<html><body>hi</body></html>");

	Write(
		"Element/Rest/Target/Microsoft/VSCode/out/vs/x.js",
		"export const X = 1;\n",
	);

	let State = std::sync::Arc::new(std::sync::Mutex::new(
		Reload::Session::State::SessionStateRow {
			Root: String::from("fixture"),

			Packages: 1,

			..Reload::Session::State::SessionStateRow::default()
		},
	));

	let Server =
		Reload::Listen::Fn_Mounted::Fn(0, Mount::Table::Fn(Land), State)
			.await
			.expect("bind");

	let Get = |Path: &'static str| {
		let Port = Server.Port;

		async move {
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

			use tokio::io::{AsyncReadExt, AsyncWriteExt};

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

use std::time::Duration;

use clap::Parser;
use LibraryRest::{
	CLI::{
		Parser::Root as CLIRoot,
		Run::Build::Watch::{
			Inject,
			Mount,
			Pipeline,
			Reload,
			Root as WatchRoot,
		},
	},
	Rewrite,
};
