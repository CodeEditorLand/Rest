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
//! - `live_payload_dir_overrides_the_embedded_program`: with `RestPayloadDir`
//!   holding `Program/Payload/WebViewPolyfills.js`, `Payload::Entries()`
//!   carries that text; after the variable is cleared the embedded program
//!   returns.
//! - `classify_maps_each_owner`: `Classify` maps a pinned Editor `.ts` to
//!   `Vscode`, a Rewrite `.ts` to `Rewrite`, a Mountain `.rs` to `Rust` and a
//!   package `Source` file to `Package`.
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
use Rest::{
	CLI::{
		Root as CliRoot,
		Run::Watch::{Inject, Pipeline, Reload, Root as WatchRoot},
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

/// One broadcast reaches a connected SSE client as one `data: reload` line.
#[tokio::test]
async fn reload_broadcasts_one_event_to_an_sse_client() {
	let Server = Reload::Fn(0).await.expect("bind a free port");

	let Port = Server.Port;

	let Mut_Stream = tokio::net::TcpStream::connect(("127.0.0.1", Port))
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

	let Previous = std::env::var("RestPayloadDir").ok();

	// SAFETY: this test is the only writer of the variable in its process.
	unsafe {
		std::env::set_var("RestPayloadDir", Directory.path());
	}

	let Entries = Rewrite::Payload::Entries();

	let Live = Entries
		.iter()
		.find(|Each| Each.Name == "WebViewPolyfills")
		.expect("entry exists");

	assert_eq!(
		Live.Program.as_ref(),
		"console.log('live payload');\n",
		"the live file is used"
	);

	match &Previous {
		Some(Value) => unsafe { std::env::set_var("RestPayloadDir", Value) },

		None => unsafe { std::env::remove_var("RestPayloadDir") },
	}

	let Embedded = Rewrite::Payload::Entries();

	let Back = Embedded
		.iter()
		.find(|Each| Each.Name == "WebViewPolyfills")
		.expect("entry exists");

	assert!(
		Back.Program.as_ref() != "console.log('live payload');\n",
		"the embedded program returns when the live dir is unset"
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

	let Rust =
		Write("Element/Mountain/Configuration/Source/a.rs", "fn main() {}\n");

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
			Pipeline::Classify(Land, &Packages, &Rust),
			Some(Pipeline::Kind::Rust)
		),
		"Mountain .rs is Rust"
	);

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
		"Rest", "Watch", "--Live", "--Port", "0",
	])
	.expect("`Watch --Live` parses");

	match Live.Verb {
		Some(Rest::CLI::Verb::Enum::Watch {
			Input,
			Output,
			Live,
			Port,
			..
		}) => {
			assert!(
				Input.is_none() && Output.is_none(),
				"no roots in live mode"
			);

			assert!(Live, "live flag set");

			assert_eq!(Port, Some(0));
		},

		_ => panic!("expected Watch verb"),
	}

	let Single = CliRoot::Struct::try_parse_from([
		"Rest", "Watch", "--Input", "in", "--Output", "out",
	])
	.expect("single-root `Watch` parses");

	match Single.Verb {
		Some(Rest::CLI::Verb::Enum::Watch { Input, Output, Live, .. }) => {
			assert_eq!(Input.as_deref(), Some("in"));

			assert_eq!(Output.as_deref(), Some("out"));

			assert!(!Live);
		},

		_ => panic!("expected Watch verb"),
	}
}
