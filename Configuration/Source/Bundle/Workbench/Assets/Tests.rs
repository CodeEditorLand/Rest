//! # Bundle::Workbench::Assets::Tests: one file under a root, creating its parent directories

use std::path::Path;

use Common::Bundle::Manifest::Model::File::ModelFile as File;

use crate::Bundle::{
	Manifest::{
		Hash::Bytes as Hash_Bytes,
		Model::{
			Asset::ModelAsset as Asset,
			Inputs::ModelInputs as Inputs,
			Manifest::ModelManifest as Manifest,
			Producer::ModelProducer as Producer,
			Runtime::ModelRuntime as Runtime,
		},
	},
	Workbench::{
		Assets::{Copy, Kind},
		Entry::Collect_Files,
	},
};

/// One file under a root, creating its parent directories.
fn Write(Root: &Path, Relative: &str, Text: &str) {
	let At = Root.join(Relative);

	if let Some(Parent) = At.parent() {
		std::fs::create_dir_all(Parent).expect("create parent");
	}

	std::fs::write(&At, Text).expect("write fixture");
}

/// Runtime assets are selected by kind; bundler output, extensions, notes and
/// escaping paths are not.
#[test]
fn kind_selects_only_runtime_assets() {
	for (Relative, Expected) in [
		("vs/base/browser/ui/button/button.css", Some("css")),
		("vs/base/browser/ui/codicons/codicon/codicon.ttf", None),
		("vs/editor/common/services/editorWebWorkerMain.js", Some("worker")),
		("vs/base/worker/workerMain.js", Some("worker")),
		("vs/base/common/worker/webWorker.js", Some("worker")),
		(
			"vs/workbench/contrib/webview/browser/pre/service-worker.js",
			Some("worker"),
		),
		("vs/foo/editor.wasm", Some("wasm")),
		("vs/workbench/browser/media/code-icon.svg", Some("asset")),
		(
			"vs/workbench/browser/media/titlebar-application-icon-dark.svg",
			Some("asset"),
		),
		(
			"vs/workbench/browser/media/titlebar-application-icon-light.svg",
			Some("asset"),
		),
		(
			"vs/platform/agentHost/browser/agentHostCryptoModule.js",
			Some("asset"),
		),
		("vs/nls.js", Some("nls")),
		("nls.messages.js", Some("nls")),
		("nls.messages.json", Some("nls")),
		("product.json", Some("product")),
		("vs/code/browser/workbench/workbench.js", None),
		("vs/base/common/network.js", None),
		("vs/foo/notes.txt", None),
		("vs/foo/declarations.d.ts", None),
		("extensions/git/package.json", None),
		("extensions/git/dist/main.js", None),
		("../escape.css", None),
		("/absolute.css", None),
		("vs//double.css", None),
		("", None),
	] {
		assert_eq!(Kind::Fn(Relative), Expected, "kind of {Relative}");
	}
}

/// The copy mirrors every selected asset, skips the bundler's own output and
/// returns sorted rows with byte lengths and hashes that match the copies.
#[test]
fn copy_mirrors_selected_assets_and_keeps_bundler_output() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Tree = Directory.path().join("tree");

	let Staging = Directory.path().join("staging");

	for (Relative, Text) in [
		("vs/base/ui/button.css", "body { color: red; }"),
		("vs/base/ui/emitted.css", "/* tree version */"),
		("vs/editor/common/services/editorWebWorkerMain.js", "export {};"),
		("vs/worker/workerMain.js", "export {};"),
		(
			"vs/workbench/services/textMate/browser/backgroundTokenization/worker/textMateTokenizationWorker.worker.js",
			"export {};",
		),
		("vs/nls.js", "export function localize() {}"),
		("nls.messages.js", "globalThis._VSCODE_NLS_MESSAGES = [];"),
		("product.json", "{\"name\":\"Land\"}"),
		("vs/code/browser/workbench/workbench.js", "// not selected"),
		("vs/base/common/notes.txt", "not an asset"),
		("extensions/git/package.json", "{}"),
	] {
		Write(&Tree, Relative, Text);
	}

	Write(&Staging, "vs/base/ui/emitted.css", "/* bundler emitted */");

	Write(&Staging, "workbench.entry.js", "export {};");

	let Copied = Copy::Fn(&Tree, &Staging).expect("copy assets");

	let Paths: Vec<&str> =
		Copied.iter().map(|Each| Each.Path.as_str()).collect();

	assert_eq!(
		Paths,
		vec![
			"nls.messages.js",
			"product.json",
			"vs/base/ui/button.css",
			"vs/editor/common/services/editorWebWorkerMain.js",
			"vs/nls.js",
			"vs/workbench/services/textMate/browser/backgroundTokenization/worker/textMateTokenizationWorker.worker.js",
			"vs/worker/workerMain.js",
		],
		"copied assets are sorted and exclude bundler output, extensions and \
		 non-assets"
	);

	assert_eq!(
		std::fs::read_to_string(Staging.join("vs/base/ui/emitted.css"))
			.expect("emitted readable"),
		"/* bundler emitted */",
		"an asset mirror must not overwrite bundler output"
	);

	assert_eq!(
		std::fs::read_to_string(Staging.join("vs/base/ui/button.css"))
			.expect("button readable"),
		"body { color: red; }",
		"a selected stylesheet is mirrored"
	);

	assert!(
		!Staging.join("extensions/git/package.json").exists(),
		"built-in extensions stay in the compiled tree"
	);

	for Asset in &Copied {
		let Source = Tree.join(&Asset.Path);

		assert_eq!(Asset.Source, Asset.Path);

		let Bytes = std::fs::read(&Source).expect("source readable");

		assert_eq!(Asset.Bytes, Bytes.len() as u64, "bytes of {}", Asset.Path);

		assert_eq!(
			Asset.SHA256,
			Hash_Bytes::Fn(&Bytes),
			"hash of {}",
			Asset.Path
		);

		assert_eq!(
			std::fs::read(Staging.join(&Asset.Path)).expect("copy readable"),
			Bytes,
			"copy bytes of {}",
			Asset.Path
		);
	}

	let Kinds: Vec<(&str, &str)> = Copied
		.iter()
		.map(|Each| (Each.Path.as_str(), Each.Kind.as_str()))
		.collect();

	assert!(Kinds.contains(&("nls.messages.js", "nls")));

	assert!(Kinds.contains(&("product.json", "product")));

	assert!(Kinds.contains(&("vs/base/ui/button.css", "css")));

	assert!(Kinds.contains(&(
		"vs/editor/common/services/editorWebWorkerMain.js",
		"worker"
	)));
}

/// The workbench product icon is a copied runtime asset: the titlebar CSS and
/// the other product-logo sheets resolve it inside the bundle, so the bundle
/// must carry the overlaid Land icon and declare it in the manifest.
#[test]
fn copy_mirrors_the_workbench_product_icon() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Tree = Directory.path().join("tree");

	let Staging = Directory.path().join("staging");

	Write(
		&Tree,
		"vs/workbench/browser/media/code-icon.svg",
		"<svg id=\"land\"/>",
	);

	Write(
		&Tree,
		"vs/workbench/browser/media/titlebar-application-icon-dark.svg",
		"<svg id=\"titlebar-dark\"/>",
	);

	Write(
		&Tree,
		"vs/workbench/browser/media/titlebar-application-icon-light.svg",
		"<svg id=\"titlebar-light\"/>",
	);

	let Copied = Copy::Fn(&Tree, &Staging).expect("copy assets");

	assert_eq!(Copied.len(), 3);

	assert_eq!(Copied[0].Kind, "asset");

	assert_eq!(Copied[0].Path, "vs/workbench/browser/media/code-icon.svg");

	assert_eq!(
		std::fs::read_to_string(
			Staging.join("vs/workbench/browser/media/code-icon.svg")
		)
		.expect("icon copy readable"),
		"<svg id=\"land\"/>"
	);

	assert_eq!(
		Copied[1].Path,
		"vs/workbench/browser/media/titlebar-application-icon-dark.svg"
	);

	assert_eq!(
		std::fs::read_to_string(Staging.join(
			"vs/workbench/browser/media/titlebar-application-icon-dark.svg"
		))
		.expect("dark titlebar icon copy readable"),
		"<svg id=\"titlebar-dark\"/>"
	);

	assert_eq!(
		Copied[2].Path,
		"vs/workbench/browser/media/titlebar-application-icon-light.svg"
	);

	assert_eq!(
		std::fs::read_to_string(Staging.join(
			"vs/workbench/browser/media/titlebar-application-icon-light.svg"
		))
		.expect("light titlebar icon copy readable"),
		"<svg id=\"titlebar-light\"/>"
	);
}

/// One complete manifest around the given files and assets.
fn Manifest_Of(Files: Vec<File>, Assets: Vec<Asset>) -> Manifest {
	Manifest {
		Schema: "land.rest.bundle.v1".to_string(),

		BuildID: "build-1".to_string(),

		Producer: Producer {
			Name: "Rest".to_string(),

			Version: "0.0.0".to_string(),
		},

		Profile: "test".to_string(),

		Route: "workbench".to_string(),

		Variant: "browser".to_string(),

		Mode: "bundled".to_string(),

		Base: "/RestBundle/browser/".to_string(),

		Entry: "workbench.entry.js".to_string(),

		Shims: Vec::new(),

		Overlays: Vec::new(),

		Files,

		Runtime: Runtime {
			VSCodeFileRoot: "/RestBundle/browser/".to_string(),

			WorkerBase: "/Worker.js".to_string(),

			NLS: "/Static/Application/vs/nls.js".to_string(),

			Product: "/Static/Application/product.json".to_string(),
		},

		Inputs: Inputs {
			SourceDigest: "digest".to_string(),

			CacheKey: "cache".to_string(),

			Entry: "workbench".to_string(),
		},

		Assets,
	}
}

/// The manifest declares copied assets additively: in `assets`, in `files`,
/// and without changing the existing runtime URL roots; an older manifest with
/// no `assets` key still reads and verifies.
#[test]
fn manifest_declares_assets_additively_and_preserves_runtime_urls() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Tree = Directory.path().join("tree");

	let Staging = Directory.path().join("staging");

	Write(&Tree, "vs/base/ui/button.css", "body {}");

	Write(&Tree, "vs/nls.js", "export function localize() {}");

	Write(&Tree, "product.json", "{\"name\":\"Land\"}");

	Write(&Staging, "workbench.entry.js", "export const Entry = 1;");

	let Assets = Copy::Fn(&Tree, &Staging).expect("copy assets");

	let Declared = Manifest_Of(
		Collect_Files::Fn(&Staging, "workbench.entry.js")
			.expect("collect files"),
		Assets.clone(),
	);

	assert_eq!(Declared.Assets, Assets);

	assert_eq!(Declared.Runtime.VSCodeFileRoot, "/RestBundle/browser/");

	assert_eq!(Declared.Runtime.WorkerBase, "/Worker.js");

	assert_eq!(Declared.Runtime.NLS, "/Static/Application/vs/nls.js");

	assert_eq!(Declared.Runtime.Product, "/Static/Application/product.json");

	let At = Staging.join("manifest.json");

	Manifest::Write(&At, &Declared).expect("write manifest");

	let Read = Manifest::Read(&At).expect("read manifest");

	assert_eq!(Read.Assets, Assets, "assets round-trip");

	for Asset in &Read.Assets {
		let File = Read
			.Files
			.iter()
			.find(|Each| Each.Path == Asset.Path)
			.unwrap_or_else(|| panic!("asset {} is not in files", Asset.Path));

		assert_eq!(File.Kind, Asset.Kind);

		assert_eq!(File.Bytes, Asset.Bytes);

		assert_eq!(File.SHA256, Asset.SHA256);
	}

	Read.Verify(&Staging).expect("manifest verifies");

	let Value: serde_json::Value =
		serde_json::from_str(&std::fs::read_to_string(&At).expect("read json"))
			.expect("parse json");

	let Rows = Value["assets"].as_array().expect("assets array");

	assert_eq!(Rows.len(), Assets.len());

	assert_eq!(Rows[0]["path"], "product.json");

	assert_eq!(Rows[0]["source"], "product.json");

	assert_eq!(Rows[0]["kind"], "product");

	assert_eq!(Rows[0]["sha256"], Assets[0].SHA256);

	// An older manifest written before `assets` existed still reads with an
	// empty asset list and verifies: the field is purely additive.
	let mut Older = Value.clone();

	Older.as_object_mut().expect("object").remove("assets");

	let Older_Manifest: Manifest =
		serde_json::from_value(Older).expect("older manifest parses");

	assert!(Older_Manifest.Assets.is_empty());

	Older_Manifest.Verify(&Staging).expect("older manifest verifies");
}

/// The generated Agent Host browser crypto bundle is mirrored into the bundle
/// mount because the bundled workbench resolves its dynamic import against
/// `_VSCODE_FILE_ROOT`.
#[test]
fn copy_mirrors_the_generated_agent_host_crypto_bundle() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Tree = Directory.path().join("tree");

	let Staging = Directory.path().join("staging");

	let Relative = "vs/platform/agentHost/browser/agentHostCryptoModule.js";

	Write(
		&Tree,
		Relative,
		"export const sodium = {}; export class CipherSuite {};\n",
	);

	let Copied = Copy::Fn(&Tree, &Staging).expect("copy assets");

	assert_eq!(Copied.len(), 1);

	assert_eq!(Copied[0].Path, Relative);

	assert_eq!(Copied[0].Kind, "asset");

	assert_eq!(
		std::fs::read_to_string(Staging.join(Relative))
			.expect("crypto copy readable"),
		"export const sodium = {}; export class CipherSuite {};\n"
	);
}
