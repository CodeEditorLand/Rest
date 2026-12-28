//! Tests for the static asset graph: classification, collection, validation,
//! unreferenced detection and write/read round-trip. Not run by the author.

use std::collections::BTreeSet;

use super::{Classify, Collect, Model::Node, Read, Validate, Write};

/// A unique scratch directory for one test.
fn Scratch(Name:&str) -> std::path::PathBuf {

	let Path = std::env::temp_dir()
		.join(format!("land-asset-graph-{}-{Name}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Path);

	std::fs::create_dir_all(&Path).expect("create scratch");

	Path
}

/// Write one relative file under `Root`, creating parents.
fn Put(Root:&std::path::Path, Relative:&str, Bytes:&[u8]) {

	let At = Root.join(Relative);

	std::fs::create_dir_all(At.parent().expect("parent")).expect("mkdir");

	std::fs::write(&At, Bytes).expect("write");
}

/// Classification is a pure function of the path: kind, MIME and route.
#[test]
fn classify_maps_kind_mime_and_route() {

	assert_eq!(
		Classify::Fn("Static/Application/vs/loader.js"),

		("script", "application/javascript", "script")
	);

	assert_eq!(
		Classify::Fn(
			"Static/Application/vs/workbench/workbench.desktop.main.css"
		),

		("style", "text/css", "css-shim")
	);

	assert_eq!(
		Classify::Fn("_astro/app.js.map"),

		("sourcemap", "application/json", "no-content")
	);

	assert_eq!(
		Classify::Fn("Static/Application/vs/nls.js"),

		("nls", "application/javascript", "nls")
	);

	assert_eq!(
		Classify::Fn("Static/Application/product.json"),

		("product", "application/json", "product")
	);

	assert_eq!(
		Classify::Fn(
			"Static/Application/vs/workbench/contrib/terminal/browser/media/xterm.js"
		),

		("script", "application/javascript", "script")
	);

	assert_eq!(
		Classify::Fn(
			"Static/Application/vs/workbench/contrib/terminal/browser/media/xterm.worker.js"
		),

		("worker", "application/javascript", "worker")
	);

	assert_eq!(
		Classify::Fn(
			"Static/Application/vs/base/browser/ui/codicons/codicon/codicon.ttf"
		),

		("font", "font/ttf", "font")
	);

	assert_eq!(
		Classify::Fn("index.html"),

		("document", "text/html", "document")
	);

	assert_eq!(
		Classify::Fn(
			"Static/Application/vs/base/browser/ui/codicons/codicon/codicon.woff2"
		),

		("font", "font/woff2", "font")
	);

	assert_eq!(
		Classify::Fn(
			"Static/Application/vs/base/browser/ui/codicons/codicon/codicon.svg"
		),

		("image", "image/svg+xml", "image")
	);

	assert_eq!(
		Classify::Fn(
			"Static/Application/vs/base/browser/ui/codicons/codicon/codicon.wasm"
		),

		("wasm", "application/wasm", "wasm")
	);

	assert_eq!(
		Classify::Fn(
			"Static/Application/vs/base/browser/ui/codicons/codicon/codicon.unknown"
		),

		("asset", "application/octet-stream", "asset")
	);
}

/// Collection hashes only the paths the predicate selects and sorts nodes.
#[test]
fn collect_hashes_selectively_and_sorts() {

	let Root = Scratch("collect");

	Put(&Root, "index.html", b"<!doctype html>");

	Put(&Root, "Static/Application/vs/loader.js", b"export {};");

	Put(&Root, "Static/Application/vs/app.css", b"body{}");

	let Graph = Collect::Fn(&Root, |Relative:&str| Relative == "index.html")
		.expect("collect");

	assert_eq!(Graph.Schema, "land.rest.asset-graph.v1");

	assert_eq!(Graph.Count, 3);

	assert_eq!(
		Graph.TotalBytes,

		(b"<!doctype html>".len() + b"export {};".len() + b"body{}".len())
			as u64
	);

	assert_eq!(Graph.Nodes[0].Path, "Static/Application/vs/app.css");

	assert_eq!(Graph.Nodes[1].Path, "Static/Application/vs/loader.js");

	assert_eq!(Graph.Nodes[2].Path, "index.html");

	assert_eq!(
		Graph.Nodes[0].Route, "css-shim",

		"workbench CSS takes the shim route"
	);

	assert_eq!(Graph.Nodes[0].SHA256, None);

	assert_eq!(Graph.Nodes[2].SHA256.as_deref().map(str::len), Some(64));

	Validate::Fn(&Graph, &["index.html"]).expect("valid");

	let All = Collect::Fn(&Root, |_| true).expect("collect all");

	assert!(All.Nodes.iter().all(|Node| Node.SHA256.is_some()));

	assert_ne!(All.Digest, Graph.Digest);

	let _ = std::fs::remove_dir_all(&Root);
}

/// Missing required paths and duplicate case-folded paths are refused.
#[test]
fn validate_refuses_missing_and_duplicate() {

	let Root = Scratch("validate");

	Put(&Root, "index.html", b"x");

	let Graph = Collect::Fn(&Root, |_| true).expect("collect");

	Validate::Fn(&Graph, &["index.html"]).expect("present");

	let Missing = Validate::Fn(&Graph, &["Worker.js"]);

	assert!(Missing.is_err(), "missing required asset must fail");

	let mut Duplicate = Graph.clone();

	Duplicate.Nodes.push(Node {
		Path:String::from("INDEX.HTML"),

		Kind:String::from("document"),

		MIME:String::from("text/html"),

		Route:String::from("document"),

		Bytes:1,

		SHA256:None,
	});

	Duplicate.Count = Duplicate.Nodes.len();

	Duplicate.TotalBytes = 2;

	Duplicate.Digest = super::Digest::Fn(&Duplicate.Nodes);

	assert!(
		Validate::Fn(&Duplicate, &[]).is_err(),

		"case-folded duplicate path must fail"
	);

	let mut Tampered = Graph.clone();

	Tampered.TotalBytes += 1;

	assert!(Validate::Fn(&Tampered, &[]).is_err(), "tampered total must fail");

	let _ = std::fs::remove_dir_all(&Root);
}

/// Unreferenced names the nodes the expected set does not contain.
#[test]
fn unreferenced_lists_stale_nodes() {

	let Root = Scratch("unreferenced");

	Put(&Root, "index.html", b"x");

	Put(&Root, "Static/Application/vs/stale.js", b"y");

	let Graph = Collect::Fn(&Root, |_| false).expect("collect");

	let Expected:BTreeSet<String> =
		["index.html".to_string()].into_iter().collect();

	assert_eq!(
		Validate::Unreferenced(&Graph, &Expected),

		vec![String::from("Static/Application/vs/stale.js")]
	);

	let _ = std::fs::remove_dir_all(&Root);
}

/// Write is idempotent and Read round-trips the validated graph.
#[test]
fn write_and_read_round_trip() {

	let Root = Scratch("roundtrip");

	Put(&Root, "index.html", b"<html></html>");

	let Graph = Collect::Fn(&Root, |_| true).expect("collect");

	let At = Root.join("asset-graph.json");

	Write::Fn(&At, &Graph).expect("write");

	let First = std::fs::metadata(&At).expect("stat").modified().ok();

	Write::Fn(&At, &Graph).expect("rewrite unchanged");

	let Second = std::fs::metadata(&At).expect("stat").modified().ok();

	assert_eq!(First, Second, "unchanged graph must not rewrite the file");

	let Read_Back = Read::Fn(&At).expect("read");

	assert_eq!(Read_Back, Graph);

	let _ = std::fs::remove_dir_all(&Root);
}
