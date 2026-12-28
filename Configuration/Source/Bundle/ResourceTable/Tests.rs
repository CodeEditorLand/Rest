//! Tests for the typed resource table: classification, asset-graph
//! consumption, host-row consumption, materialization, generated Rust
//! constants and document round-trip. Not run by the author.

use std::path::PathBuf;

use super::{
	Classify,
	Collect,
	Constant,
	Materialize,
	Model::{Mode, Row, Table, Variant},
	Read,
	Render,
	Validate,
	Write,
};

/// A unique scratch directory for one test.
fn Scratch(Name:&str) -> PathBuf {

	let Path = std::env::temp_dir()
		.join(format!("land-resource-table-{}-{Name}", std::process::id()));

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

/// One row with every metadata field set.
fn Sample(
	Host:&str,

	Source:&str,

	Destination:&str,

	Variant:Variant,

	Mode:Mode,
) -> Row {

	Row {
		Host:Host.to_string(),

		Source:Source.to_string(),

		Variant,

		Destination:Destination.to_string(),

		Mode,

		Kind:String::from("asset"),

		MIME:String::from("application/octet-stream"),

		Route:String::from("asset"),

		Bytes:0,

		SHA256:None,
	}
}

/// Classification separates resource families over the asset-graph kind.
#[test]
fn classify_maps_resource_variants() {

	assert_eq!(Classify::Fn("Static/Application/vs/nls.js").0, Variant::NLS);

	assert_eq!(
		Classify::Fn("Static/Application/product.json").0,

		Variant::Product
	);

	assert_eq!(
		Classify::Fn(
			"Static/Application/vs/editor/common/services/editorWebWorkerMain.js"
		)
		.0,

		Variant::Worker
	);

	assert_eq!(
		Classify::Fn(
			"Static/Application/vs/base/browser/ui/codicons/codicon/codicon.ttf"
		)
		.0,

		Variant::Codicon
	);

	assert_eq!(
		Classify::Fn(
			"Static/Application/extensions/theme-defaults/themes/dark_plus.json"
		)
		.0,

		Variant::Theme
	);

	assert_eq!(
		Classify::Fn(
			"Static/Application/extensions/markdown-language-features/webview-out/markdown-preview.js"
		)
		.0,

		Variant::Webview
	);

	assert_eq!(
		Classify::Fn("Static/Application/vs/editor/fonts/code.ttf").0,

		Variant::Font
	);

	assert_eq!(Classify::Fn("index.html").0, Variant::Document);
}

/// The runtime asset selector keeps the workbench bundle contract.
#[test]
fn runtime_kind_selects_only_runtime_assets() {

	for (Relative, Expected) in [
		("vs/base/browser/ui/button/button.css", Some("css")),

		("vs/base/browser/ui/codicons/codicon/codicon.ttf", None),

		("vs/editor/common/services/editorWebWorkerMain.js", Some("worker")),

		("vs/foo/editor.wasm", Some("wasm")),

		("vs/workbench/browser/media/code-icon.svg", Some("asset")),

		(
			"vs/platform/agentHost/browser/agentHostCryptoModule.js",

			Some("asset"),
		),

		("vs/nls.js", Some("nls")),

		("nls.messages.js", Some("nls")),

		("product.json", Some("product")),

		("vs/code/browser/workbench/workbench.js", None),

		("vs/foo/notes.txt", None),

		("extensions/git/package.json", None),

		("../escape.css", None),

		("/absolute.css", None),

		("vs//double.css", None),

		("", None),
	] {
		assert_eq!(
			Classify::Runtime_Kind(Relative),

			Expected,

			"runtime kind of {Relative}"
		);
	}
}

/// Host rows become one typed table and validate; the Tauri rows include the
/// disk resources, the embedded frontend entries and the server entry.
#[test]
fn host_rows_build_a_validated_table() {

	let Hosts = Collect::Hosts();

	assert!(Hosts.iter().any(|Host| Host == "Tauri"));

	assert!(Hosts.iter().any(|Host| Host == "Tauri-Embed"));

	assert!(Hosts.iter().any(|Host| Host == "Tauri-Server"));

	let Tauri = Collect::From_Host("Tauri");

	Validate::Fn(&Tauri).expect("valid Tauri table");

	assert!(Tauri.Rows.iter().any(|Row| {
		Row.Destination == "Static/Application/vs" && Row.Mode == Mode::Disk
	}));

	let Embed = Collect::From_Host("Tauri-Embed");

	assert!(Embed.Rows.iter().any(|Row| {
		Row.Destination == "index.html" && Row.Mode == Mode::Embed
	}));

	let Server = Collect::From_Host("Tauri-Server");

	assert!(Server.Rows.iter().any(|Row| {
		Row.Destination == "Server/Target/Microsoft/VSCode/serve.js"
	}));

	let Frontend = Collect::From_Frontend();

	Validate::Fn(&Frontend).expect("valid Frontend table");

	assert!(Frontend.Rows.iter().any(|Row| {
		Row.Destination == "Static/Application/extensions.manifest.json"
	}));

	let _ = Collect::Frontend_Sources(std::path::Path::new("."));
}

/// The existing asset graph is consumed into rows with one variant per node.
#[test]
fn asset_graph_becomes_resource_rows() {

	let Root = Scratch("graph");

	Put(&Root, "index.html", b"<!doctype html>");

	Put(&Root, "Static/Application/vs/nls.js", b"export {};");

	Put(
		&Root,

		"Static/Application/vs/base/browser/ui/codicons/codicon/codicon.ttf",

		b"font",
	);

	let Graph = crate::Bundle::AssetGraph::Collect::Fn(&Root, |_| true)
		.expect("collect asset graph");

	let Table = Collect::From_Graph(&Graph, "Tauri-Embed");

	Validate::Fn(&Table).expect("valid graph table");

	assert_eq!(Table.Count, Graph.Count);

	assert_eq!(Table.TotalBytes, Graph.TotalBytes);

	let NLS = Table
		.Rows
		.iter()
		.find(|Row| Row.Destination.ends_with("vs/nls.js"))
		.expect("nls row");

	assert_eq!(NLS.Variant, Variant::NLS);

	assert_eq!(NLS.Mode, Mode::Embed);

	assert_eq!(NLS.Source, NLS.Destination);

	let Codicon = Table
		.Rows
		.iter()
		.find(|Row| Row.Destination.ends_with("codicon.ttf"))
		.expect("codicon row");

	assert_eq!(Codicon.Variant, Variant::Codicon);

	assert_eq!(Codicon.Kind, "font");

	let Constants =
		Collect::Include_From_Graph(&Graph, "Tauri-Embed", "Target/frontend");

	Validate::Fn(&Constants).expect("valid include table");

	let Rust = Render::Rust(&Constants);

	assert!(Rust.contains("include_bytes!"), "binary hot resources embed");

	assert!(Rust.contains("include_str!"), "text hot resources embed");

	assert!(
		Rust.contains("Target/frontend/index.html"),

		"include source is prefixed by the materialized tree root"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

/// The materializer writes, skips unchanged destinations and leaves
/// include/constant rows to the generated Rust renderer.
#[test]
fn materializer_writes_skips_and_renders_constants() {

	let Root = Scratch("materialize");

	let Source = Root.join("source");

	Put(&Source, "Static/Application/product.json", b"{\"name\":\"Land\"}");

	Put(&Source, "Static/Application/vs/nls.js", b"export {};");

	let Table = Table::Assemble(vec![
		Sample(
			"Tauri-Embed",

			"Static/Application/product.json",

			"Static/Application/product.json",

			Variant::Product,

			Mode::Embed,
		),

		Sample(
			"Tauri-Embed",

			"Static/Application/vs/nls.js",

			"Static/Application/vs/nls.js",

			Variant::NLS,

			Mode::Embed,
		),

		Sample(
			"Generated",

			"Target/frontend/Static/Application/product.json",

			"Product",

			Variant::Product,

			Mode::Include_Bytes,
		),

		Sample(
			"Generated",

			"Target/frontend/Static/Application/vs/nls.js",

			"NLS_Script",

			Variant::NLS,

			Mode::Include_String,
		),

		Sample(
			"Generated",

			"generated",

			"Static/Application/vs",

			Variant::Constant,

			Mode::Constant,
		),
	]);

	let Destination = Root.join("dest");

	let First =
		Materialize::Fn(&Table, &Source, &Destination).expect("materialize");

	assert_eq!(First.len(), 2, "only file-backed rows are copied");

	assert_eq!(
		std::fs::read(Destination.join("Static/Application/product.json"))
			.expect("product"),

		b"{\"name\":\"Land\"}"
	);

	let Second = Materialize::Fn(&Table, &Source, &Destination)
		.expect("materialize again");

	assert!(
		Second
			.iter()
			.all(|Each| matches!(Each, Materialize::Outcome::Skipped { .. }))
	);

	let Rust = Render::Rust(&Table);

	assert!(Rust.contains("include_bytes!"));

	assert!(Rust.contains("include_str!"));

	assert!(Rust.contains("pub const Generated_Product:"));

	let Rust_At = Root.join("generated.rs");

	Materialize::Rust(&Table, &Rust_At).expect("write generated Rust");

	assert_eq!(
		std::fs::read_to_string(&Rust_At).expect("generated text"),

		Rust
	);

	let Runtime = Render::Runtime::Fn();

	assert!(Runtime.contains("pub mod Tauri"));

	assert!(Runtime.contains("pub mod Tauri_Server"));

	assert!(Runtime.contains("Serve_Script"));

	assert!(Runtime.contains("Cocoon_Main_Script"));

	assert!(Runtime.contains("pub mod Frontend"));

	assert!(Runtime.contains("Static_Application"));

	assert_eq!(Constant::Quote("a\"b\\c\n"), "\"a\\\"b\\\\c\\n\"");

	let _ = std::fs::remove_dir_all(&Root);
}

/// Write is idempotent and Read round-trips the validated table.
#[test]
fn write_and_read_round_trip() {

	let Root = Scratch("roundtrip");

	let Table = Collect::From_Host("Tauri");

	let At = Root.join("resource-table.json");

	Write::Fn(&At, &Table).expect("write");

	let First = std::fs::metadata(&At).expect("stat").modified().ok();

	Write::Fn(&At, &Table).expect("rewrite unchanged");

	let Second = std::fs::metadata(&At).expect("stat").modified().ok();

	assert_eq!(First, Second, "unchanged table must not rewrite the file");

	let Read_Back = Read::Fn(&At).expect("read");

	assert_eq!(Read_Back, Table);

	let _ = std::fs::remove_dir_all(&Root);
}
