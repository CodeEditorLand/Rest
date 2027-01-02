//! # Test::Extension::WebviewBuildsUpstreamMermaidAndPDFOutputs: `Extension::Webview` builds the pinned `mermaid-markdown-features` preview sources into the `webview-out/` folder the manifest and runtime code load

/// `Extension::Webview` builds the pinned upstream `mermaid-markdown-features`
/// preview sources into the `webview-out/` folder the extension's manifest and
/// runtime code load: the five script entries, shared chunks beside them, the
/// codicon stylesheet with its font inlined, and the diagram stylesheet text
/// embedded in a chunk.
///
/// The sources are copied from the pinned upstream extensions tree into a
/// temporary staging root under `Target/tmp/` so package resolution walks up
/// to Rest's installed `node_modules`, exactly as a real staging root under
/// `Target/` does.
#[tokio::test]
async fn Mermaid_Webview_Produces_Manifest_Entries_And_Shared_Chunks() {
	let Paths = LibraryRest::Layout::Default::Fn::Fn();

	let Upstream = Path::new(Paths.Dependency)
		.join(Paths.Extension)
		.join("mermaid-markdown-features");

	assert!(
		Upstream.join("preview-src/markdown/index.ts").is_file(),
		"the pinned upstream mermaid-markdown-features preview sources \
		 must exist at {}",
		Upstream.display()
	);

	let Root = Unique_Root("land-webview-mermaid");

	let Extension = Root.join("mermaid-markdown-features");

	Copy_Directory(&Upstream.join("src"), &Extension.join("src"));

	Copy_Directory(
		&Upstream.join("preview-src"),
		&Extension.join("preview-src"),
	);

	std::fs::copy(
		Upstream.join("package.json"),
		Extension.join("package.json"),
	)
	.expect("copy mermaid package.json");

	let Written = LibraryRest::Extension::Webview::Fn(&Root).await.expect(
		"mermaid-markdown-features webview builds from upstream sources",
	);

	let Output = Extension.join("webview-out");

	let Entries = [
		"markdown-preview.js",
		"notebook.js",
		"markdown-editor.js",
		"chat.js",
		"diagram-editor.js",
	];

	// Every script entry exists and is an ES module whose relative chunk
	// imports resolve to files beside it in `webview-out/`.
	for Name in Entries {
		let Built = Output.join(Name);

		assert!(
			Built.is_file(),
			"mermaid webview entry {Name} missing at {}",
			Built.display()
		);

		let Text = std::fs::read_to_string(&Built)
			.expect("read mermaid webview entry");

		assert!(!Text.is_empty(), "{Name} must not be empty");

		let Imports = Relative_Imports(&Text);

		assert!(
			!Imports.is_empty(),
			"{Name} must import its shared chunks from webview-out/: {Text}"
		);

		for Specifier in Imports {
			let Chunk = Output.join(Specifier.trim_start_matches("./"));

			assert!(
				Chunk.is_file(),
				"{Name} imports {Specifier}, which was not emitted at {}",
				Chunk.display()
			);
		}
	}

	// The codicon stylesheet entry carries the font as a data URL; no font
	// file is emitted beside it.
	let Stylesheet = Output.join("codicon.css");

	assert!(
		Stylesheet.is_file(),
		"mermaid codicon.css missing at {}",
		Stylesheet.display()
	);

	let Codicon =
		std::fs::read_to_string(&Stylesheet).expect("read mermaid codicon.css");

	assert!(
		Codicon.contains("data:font/ttf;base64,"),
		"codicon.css must inline the codicon font as a data URL"
	);

	assert!(
		!Codicon.contains("codicon.ttf"),
		"codicon.css must not leave a relative font URL behind"
	);

	assert!(
		Codicon.contains("@font-face") && Codicon.contains(".codicon"),
		"codicon.css must keep its font face and icon rules"
	);

	// Shared chunks: at least one script that is not an entry, and the
	// diagram stylesheet text (with its inlined codicon import and font)
	// lives inside a chunk.
	let mut Chunks = 0usize;

	let mut Embedded = false;

	for Each in std::fs::read_dir(&Output).expect("read webview-out") {
		let Path = Each.expect("webview-out entry").path();

		let Name = Path
			.file_name()
			.and_then(|Each| Each.to_str())
			.unwrap_or("")
			.to_string();

		if Path.extension().and_then(|Each| Each.to_str()) == Some("ttf") {
			panic!(
				"the codicon font must be inlined, not emitted at {}",
				Path.display()
			);
		}

		if Path.extension().and_then(|Each| Each.to_str()) != Some("js") {
			continue;
		}

		if !Entries.contains(&Name.as_str()) {
			Chunks += 1;
		}

		let Text = std::fs::read_to_string(&Path).expect("read emitted chunk");

		if Text.contains("mermaid-zoom-controls")
			&& Text.contains("data:font/ttf;base64,")
			&& Text.contains(".codicon")
		{
			Embedded = true;
		}
	}

	assert!(
		Chunks >= 1,
		"the grouped mermaid build must emit shared chunks beside the \
		 entries, found {Chunks}"
	);

	assert!(
		Embedded,
		"diagramStyles.css text with its inlined codicon stylesheet and \
		 font must be embedded in an emitted chunk"
	);

	// The two paths the upstream manifest declares resolve to the emitted
	// files.
	let Manifest: serde_json::Value = serde_json::from_str(
		&std::fs::read_to_string(Upstream.join("package.json"))
			.expect("read upstream mermaid manifest"),
	)
	.expect("parse upstream mermaid manifest");

	let Preview = Manifest["contributes"]["markdown.previewScripts"][0]["path"]
		.as_str()
		.expect("manifest declares markdown.previewScripts[0].path");

	let Notebook = Manifest["contributes"]["notebookRenderer"][0]["entrypoint"]
		["path"]
		.as_str()
		.expect("manifest declares notebookRenderer[0].entrypoint.path");

	for Declared in [Preview, Notebook] {
		assert!(
			Declared.starts_with("./webview-out/"),
			"unexpected mermaid manifest path {Declared}"
		);

		let Resolved = Extension.join(Declared.trim_start_matches("./"));

		assert!(
			Resolved.is_file(),
			"manifest-declared {Declared} was not produced at {}",
			Resolved.display()
		);
	}

	assert!(
		Written >= 6,
		"expected at least the five scripts and codicon.css, got {Written}"
	);

	let _ = std::fs::remove_dir_all(Root.parent().expect("fixture root"));
}

/// `Extension::Webview` builds the pinned upstream `pdf-preview` preview
/// script and stylesheet into `preview-out/` and copies the pdf.js worker,
/// the eight CJK CMaps with their license, the standard fonts and the
/// annotation images with the loading indicator from the installed
/// `pdfjs-dist`.
#[tokio::test]
async fn PDF_Webview_Produces_Script_Stylesheet_And_Assets() {
	let Paths = LibraryRest::Layout::Default::Fn::Fn();

	let Upstream =
		Path::new(Paths.Dependency).join(Paths.Extension).join("pdf-preview");

	assert!(
		Upstream.join("preview-src/index.ts").is_file(),
		"the pinned upstream pdf-preview preview sources must exist at {}",
		Upstream.display()
	);

	let Root = Unique_Root("land-webview-pdf");

	let Extension = Root.join("pdf-preview");

	Copy_Directory(
		&Upstream.join("preview-src"),
		&Extension.join("preview-src"),
	);

	std::fs::copy(
		Upstream.join("package.json"),
		Extension.join("package.json"),
	)
	.expect("copy pdf package.json");

	let Written = LibraryRest::Extension::Webview::Fn(&Root)
		.await
		.expect("pdf-preview webview builds from upstream sources");

	let Package =
		LibraryRest::Modules::ResolveFrom::Fn(&Extension, "pdfjs-dist")
			.expect("pdfjs-dist resolves from the fixture staging root");

	let Output = Extension.join("preview-out");

	// The preview script.
	let Script = Output.join("index.js");

	assert!(
		Script.is_file(),
		"pdf preview script missing at {}",
		Script.display()
	);

	let Text =
		std::fs::read_to_string(&Script).expect("read pdf preview script");

	assert!(
		Text.contains("pdf.worker.min.mjs") && Text.contains("pdfjs/"),
		"the preview script must keep the pdf.js worker and asset base URLs"
	);

	// The combined stylesheet: pdf.js viewer stylesheet first, the preview's
	// own stylesheet second, with the viewer's image URL left verbatim.
	let Stylesheet = Output.join("index.css");

	assert!(
		Stylesheet.is_file(),
		"pdf preview stylesheet missing at {}",
		Stylesheet.display()
	);

	let CSS = std::fs::read_to_string(&Stylesheet)
		.expect("read pdf preview stylesheet");

	let Viewer = CSS.find("--button-primary-bg-color").unwrap_or_else(|| {
		panic!("the pdf.js viewer stylesheet must be part of index.css")
	});

	let Preview = CSS.find("#pageError:empty").unwrap_or_else(|| {
		panic!("the pdf-preview index.css rules must be part of index.css")
	});

	assert!(
		Viewer < Preview,
		"the pdf.js viewer stylesheet must come before the preview stylesheet"
	);

	assert!(
		CSS.contains("images/loading-icon.gif"),
		"the viewer stylesheet must keep its relative image URLs"
	);

	assert!(
		!CSS.contains("@import"),
		"the combined stylesheet must not leave an @import behind"
	);

	// Worker.
	let Worker = Output.join("pdfjs/pdf.worker.min.mjs");

	assert!(Worker.is_file(), "pdf.js worker missing at {}", Worker.display());

	assert_eq!(
		std::fs::metadata(&Worker).expect("worker metadata").len(),
		std::fs::metadata(Package.join("build/pdf.worker.min.mjs"))
			.expect("installed worker metadata")
			.len()
	);

	// Eight CJK CMaps and their license.
	let mut CMaps = 0usize;

	for Each in std::fs::read_dir(Package.join("cmaps")).expect("read cmaps") {
		let Name = Each
			.expect("cmap entry")
			.file_name()
			.to_string_lossy()
			.into_owned();

		if !Name.ends_with(".bcmap") {
			continue;
		}

		let Built = Output.join("pdfjs/cmaps").join(&Name);

		assert!(
			Built.is_file(),
			"pdf.js CMap {Name} missing at {}",
			Built.display()
		);

		CMaps += 1;
	}

	assert_eq!(CMaps, 8, "the installed pdfjs-dist must provide eight CMaps");

	assert!(Output.join("pdfjs/cmaps/LICENSE").is_file());

	// Standard fonts and their license.
	for Name in ["FoxitSymbol.pfb", "FoxitDingbats.pfb", "LICENSE_FOXIT"] {
		let Built = Output.join("pdfjs/standard_fonts").join(Name);

		assert!(
			Built.is_file(),
			"pdf.js standard font {Name} missing at {}",
			Built.display()
		);
	}

	// Annotation images and the loading indicator; other viewer-control
	// images are intentionally not copied.
	let Images = Package.join("web/images");

	let mut Expected = 0usize;

	for Each in std::fs::read_dir(&Images).expect("read pdf.js images") {
		let Name = Each
			.expect("image entry")
			.file_name()
			.to_string_lossy()
			.into_owned();

		let Built = Output.join("images").join(&Name);

		if Name.starts_with("annotation-") || Name == "loading-icon.gif" {
			assert!(
				Built.is_file(),
				"pdf.js image {Name} missing at {}",
				Built.display()
			);

			Expected += 1;
		} else {
			assert!(
				!Built.exists(),
				"pdf.js image {Name} is not loaded by the preview and must \
				 not be copied"
			);
		}
	}

	assert!(
		Expected >= 12,
		"expected annotation-* images and loading-icon.gif, found {Expected}"
	);

	assert!(Output.join("images/loading-icon.gif").is_file());

	assert_eq!(
		std::fs::read_dir(Output.join("images"))
			.expect("read copied images")
			.count(),
		Expected,
		"only annotation-* images and loading-icon.gif are copied"
	);

	// index.js, index.css, worker, eight CMaps, cmaps LICENSE, three standard
	// font files, and the images.
	assert!(
		Written >= 2 + 1 + 8 + 1 + 3 + Expected,
		"expected at least {} files written, got {Written}",
		2 + 1 + 8 + 1 + 3 + Expected
	);

	let _ = std::fs::remove_dir_all(Root.parent().expect("fixture root"));
}

/// A fresh staging root relative to the crate root (the test process working
/// directory) under `Target/tmp/`, so package resolution from the copied
/// extension directories walks up to Rest's installed `node_modules`.
fn Unique_Root(Prefix: &str) -> std::path::PathBuf {
	let Unique = format!(
		"{Prefix}-{}-{}",
		std::process::id(),
		std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			.map(|Each| Each.as_nanos())
			.unwrap_or(0)
	);

	std::path::PathBuf::from("Target")
		.join("tmp")
		.join(Unique)
		.join("extensions")
}

/// Recursively copy `Source` into `Destination` (files only; the upstream
/// preview trees hold no symlinks).
fn Copy_Directory(Source: &Path, Destination: &Path) {
	std::fs::create_dir_all(Destination).expect("create fixture directory");

	for Each in std::fs::read_dir(Source).expect("read fixture directory") {
		let Each = Each.expect("fixture entry");

		let Path = Each.path();

		let Target = Destination.join(Each.file_name());

		if Path.is_dir() {
			Copy_Directory(&Path, &Target);
		} else {
			std::fs::copy(&Path, &Target).expect("copy fixture file");
		}
	}
}

/// The relative `./...` module specifiers a minified ES module entry imports
/// (`from"./chunk.js"` or `import"./chunk.js"`, either quote style).
fn Relative_Imports(Text: &str) -> Vec<String> {
	let mut Found = Vec::new();

	for Marker in ["from\"./", "from'./", "import\"./", "import'./"] {
		let Quote = match Marker.contains('"') {
			true => '"',

			false => '\'',
		};

		let mut Rest = Text;

		while let Some(Index) = Rest.find(Marker) {
			let Body = &Rest[Index + Marker.len()..];

			if let Some(End) = Body.find(Quote) {
				Found.push(format!("./{}", &Body[..End]));
			}

			Rest = &Rest[Index + Marker.len()..];
		}
	}

	Found
}

use std::path::Path;
