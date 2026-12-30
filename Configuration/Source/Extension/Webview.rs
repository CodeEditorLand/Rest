//! # Extension::Webview: bundle the declared notebook renderer, preview and
//! # webview scripts
//!
//! ## Contract
//!
//! - `Fn(Base:&Path) -> Result<usize>`: bundles every notebook renderer and
//!   webview preview script a shipped built-in declares from its TypeScript
//!   source with Rolldown's OXC transform (browser platform) into the file the
//!   extension's manifest names:
//!   - `notebook-renderers/src/index.ts` -> `renderer-out/index.js` (the
//!     built-in notebook output renderer declared by `notebookRenderer`);
//!   - `ipynb/notebook-src/cellAttachmentRenderer.ts` ->
//!     `notebook-out/cellAttachmentRenderer.js` (the markdown cell-attachment
//!     renderer);
//!   - `ipynb/out/notebookSerializerWorker.web.js` ->
//!     `dist/browser/notebookSerializerWorker.js` (the browser notebook
//!     serializer worker, a classic worker script so CommonJS);
//!   - `markdown-language-features/notebook/index.ts` ->
//!     `notebook-out/index.js` (the markdown-it renderer the notebook renderers
//!     extend);
//!   - `markdown-math/notebook/katex.ts` -> `notebook-out/katex.js` (the KaTeX
//!     notebook renderer, with `katex` aliased to the installed KaTeX package),
//!     plus `katex.min.css` and its `.woff2` fonts under `notebook-out/`;
//!   - `markdown-language-features/preview-src/index.ts` -> `media/index.js`
//!     and `simple-browser/preview-src/index.ts` -> `media/index.js` (the
//!     custom-editor preview scripts). The Markdown preview imports the
//!     `lodash.throttle` devDependency, which Land's pnpm workspace does not
//!     install; that exact module specifier is aliased to the embedded
//!     `Webview/Throttle.cjs` shim so the browser bundle contains no unresolved
//!     bare `require`.
//!   - `mermaid-markdown-features`: upstream `esbuild.webview.mts` builds every
//!     webview entry together into one `webview-out/` folder so the webviews
//!     share their chunks and the extension contains Mermaid once. Rest emits
//!     the same six products from the pinned `preview-src`:
//!     - `preview-src/markdown/index.ts` -> `webview-out/markdown-preview.js`
//!     - `preview-src/notebook/index.ts` -> `webview-out/notebook.js`
//!     - `preview-src/markdownEditor/index.ts` ->
//!       `webview-out/markdown-editor.js`
//!     - `preview-src/chat/index.ts` -> `webview-out/chat.js`
//!     - `preview-src/chat/index-editor.ts` -> `webview-out/diagram-editor.js`
//!     - `@vscode/codicons/dist/codicon.css` -> `webview-out/codicon.css`, with
//!       the codicon font inlined as a `font/ttf` data URL.
//!     The five scripts are one Rolldown build with code splitting enabled,
//!     so shared chunks land beside the entries in `webview-out/`.
//!     `preview-src/shared/diagramStyles.css` is supplied to the bundle as a
//!     text module whose `@import '@vscode/codicons/dist/codicon.css'` is
//!     replaced by the font-inlined codicon stylesheet, mirroring upstream's
//!     `css-text` plugin (a nested esbuild over the stylesheet returning a
//!     JavaScript string).
//!   - `pdf-preview`: `preview-src/index.ts` -> `preview-out/index.js` (ESM,
//!     minified; its `pdfjs-dist/web/pdf_viewer.css` and `./index.css` imports
//!     are CSS-only and contribute nothing to the script). Those two
//!     stylesheets are written in import order to `preview-out/index.css`,
//!     which the preview HTML links. The pdf.js runtime files the preview loads
//!     are copied from the installed `pdfjs-dist`: `build/pdf.worker.min.mjs`
//!     -> `preview-out/pdfjs/pdf.worker.min.mjs`; the eight CJK CMaps and
//!     `cmaps/LICENSE` -> `preview-out/pdfjs/cmaps/`;
//!     `standard_fonts/{FoxitSymbol.pfb,FoxitDingbats.pfb,LICENSE_FOXIT}` ->
//!     `preview-out/pdfjs/standard_fonts/`; `web/images/annotation-*` and
//!     `web/images/loading-icon.gif` -> `preview-out/images/`.
//! - `Assets(Base:&Path) -> Result<usize>`: copies the `@vscode/codicons`
//!   stylesheet and font into `simple-browser/media/`, the two files its
//!   webview HTML loads beside `media/index.js`, and the installed KaTeX
//!   stylesheet and fonts into `markdown-math/notebook-out/`.
//! - Notebook renderer and preview scripts are emitted as ES modules; the
//!   notebook serializer worker is emitted as CommonJS because the browser
//!   serializer constructs it with `new Worker(url)`, a classic worker script.
//! - Refuses a Rolldown failure, a missing output file, or a missing
//!   `@vscode/codicons`/`katex`/`pdfjs-dist` package as an error instead of
//!   leaving a declared entrypoint absent.
//!
//! ## Limits
//!
//! - Every entry is produced by Rolldown in this process; no upstream npm
//!   script or `esbuild` binary is invoked. Rolldown no longer bundles CSS, so
//!   the stylesheets are assembled by Rest rather than by a CSS bundler:
//!   `webview-out/codicon.css`, `preview-out/index.css` and the inlined
//!   `diagramStyles.css` text are not minified, and pdf.js viewer `url(...)`
//!   references are kept verbatim (the preview loads only the copied annotation
//!   images and loading indicator). `diagramStyles.css` is expected to carry no
//!   `@import` other than the codicon stylesheet.
//! - `mermaid-markdown-features` and `pdf-preview` outputs are produced when
//!   their pinned `preview-src` entry is staged; an extension whose preview
//!   sources are entirely absent is skipped, like every other entry. Once a
//!   preview source is present, every declared output and every pdf.js asset is
//!   required and a Rolldown failure, a missing output or a missing asset is an
//!   error rather than a silently incomplete webview.
//! - Bundles are rebuilt on every compile run, like `Extension::Browser`;
//!   hashed chunks from an earlier run are not pruned from `webview-out/`.
//! - `simple-browser`'s codicon stylesheet is copied verbatim beside its font
//!   instead of inlining the font as a data URL; the relative `url(...)` the
//!   stylesheet already uses resolves to the copied font.
//! - `markdown-language-features` preview aliases `lodash.throttle` (an
//!   upstream devDependency bundled by upstream `esbuild.webview.mts`, not a
//!   declared runtime dependency) to the authored `Webview/Throttle.cjs`
//!   implementation of the throttle contract. The shim lives only inside the
//!   emitted `media/index.js`; nothing is placed in the staged extension's
//!   `node_modules`.
//! - `markdown-math` bundles the KaTeX the workspace installs (`katex`), not
//!   the nested copy `@vscode/markdown-it-katex` pins; the renderer only calls
//!   `renderToString` and loads `katex.min.css`/fonts, which both distributions
//!   provide.
//! - The grouped builds resolve their packages (`mermaid`, `@mermaid-js/*`,
//!   `@iconify-json/*`, `@vscode/web-editors`, `@vscode/codicons`,
//!   `pdfjs-dist`) from the installed workspace `node_modules`. Rest pins
//!   `mermaid` and `@mermaid-js/layout-tidy-tree` 13.x and `pdfjs-dist`
//!   6.5.438; the pinned preview sources and the pdf.js asset layout above
//!   bundle against those installed versions.
//!
//! Because: upstream builds each of these webview entries with its own
//! `esbuild.webview.mts` / `esbuild.notebook.mts` script; Rest already ships
//! Rolldown with OXC's TypeScript transform, so the same entrypoints can be
//! bundled at build time from the pinned sources without invoking an upstream
//! npm script.

/// One webview entry a shipped built-in declares: the extension directory,
/// the TypeScript/JavaScript source relative to it, the output file relative
/// to it, whether the output is an ES module (otherwise CommonJS), and an
/// optional package name to alias to its installed directory.
struct Entry {
	Extension:&'static str,

	Source:&'static str,

	Destination:&'static str,

	Module:bool,

	Alias:Option<&'static str>,

	/// An exact module specifier and the authored CommonJS source that
	/// replaces it inside this bundle (used for a missing devDependency the
	/// upstream webview build bundles).
	Shim:Option<(&'static str, &'static str)>,
}

/// The authored `lodash.throttle` replacement embedded into the Markdown
/// preview bundle.
const THROTTLE_SHIM:&str = include_str!("Webview/Throttle.cjs");

/// The webview entries this product produces, in emission order.
const ENTRIES:&[Entry] = &[
	Entry {
		Extension:"notebook-renderers",

		Source:"src/index.ts",

		Destination:"renderer-out/index.js",

		Module:true,

		Alias:None,

		Shim:None,
	},
	Entry {
		Extension:"ipynb",

		Source:"notebook-src/cellAttachmentRenderer.ts",

		Destination:"notebook-out/cellAttachmentRenderer.js",

		Module:true,

		Alias:None,

		Shim:None,
	},
	Entry {
		Extension:"ipynb",

		Source:"out/notebookSerializerWorker.web.js",

		Destination:"dist/browser/notebookSerializerWorker.js",

		Module:false,

		Alias:None,

		Shim:None,
	},
	Entry {
		Extension:"markdown-language-features",

		Source:"notebook/index.ts",

		Destination:"notebook-out/index.js",

		Module:true,

		Alias:None,

		Shim:None,
	},
	Entry {
		Extension:"markdown-math",

		Source:"notebook/katex.ts",

		Destination:"notebook-out/katex.js",

		Module:true,

		Alias:Some("katex"),

		Shim:None,
	},
	Entry {
		Extension:"markdown-language-features",

		Source:"preview-src/index.ts",

		Destination:"media/index.js",

		Module:true,

		Alias:None,

		Shim:Some(("lodash.throttle", THROTTLE_SHIM)),
	},
	Entry {
		Extension:"simple-browser",

		Source:"preview-src/index.ts",

		Destination:"media/index.js",

		Module:true,

		Alias:None,

		Shim:None,
	},
];

/// One script entry of the grouped `mermaid-markdown-features` webview build:
/// the flat output name upstream's `esbuild.webview.mts` gives the entry, and
/// its source relative to the extension directory.
struct Grouped_Entry {
	Name:&'static str,

	Source:&'static str,
}

/// The `mermaid-markdown-features` webview output folder, shared by every
/// entry and its chunks.
const MERMAID_OUTPUT:&str = "webview-out";

/// The stylesheet entry `mermaid-markdown-features` emits beside its scripts.
const MERMAID_STYLESHEET:&str = "codicon.css";

/// The five script entries of the grouped `mermaid-markdown-features`
/// webview build, in upstream emission order.
const MERMAID_ENTRIES:&[Grouped_Entry] = &[
	Grouped_Entry {
		Name:"markdown-preview",

		Source:"preview-src/markdown/index.ts",
	},
	Grouped_Entry { Name:"notebook", Source:"preview-src/notebook/index.ts" },
	Grouped_Entry {
		Name:"markdown-editor",

		Source:"preview-src/markdownEditor/index.ts",
	},
	Grouped_Entry { Name:"chat", Source:"preview-src/chat/index.ts" },
	Grouped_Entry {
		Name:"diagram-editor",

		Source:"preview-src/chat/index-editor.ts",
	},
];

/// The `pdf-preview` extension directory under the staging root.
const PDF_EXTENSION:&str = "pdf-preview";

/// The `pdf-preview` webview output folder the preview HTML loads from.
const PDF_OUTPUT:&str = "preview-out";

/// The `pdf-preview` preview script source relative to the extension.
const PDF_ENTRY:&str = "preview-src/index.ts";

/// The `pdf-preview` stylesheet source relative to the extension; it is
/// concatenated after the pdf.js viewer stylesheet.
const PDF_STYLESHEET:&str = "preview-src/index.css";

/// The pdf.js viewer stylesheet relative to the installed `pdfjs-dist`.
const PDF_VIEWER_STYLESHEET:&str = "web/pdf_viewer.css";

/// The pdf.js worker relative to the installed `pdfjs-dist`; copied to
/// `pdfjs/pdf.worker.min.mjs`.
const PDF_WORKER:&str = "build/pdf.worker.min.mjs";

/// The CJK CMaps copied from `pdfjs-dist/cmaps/` to `preview-out/pdfjs/cmaps/`
/// (the `.bcmap` suffix is added when copying).
const PDF_CMAPS:&[&str] = &[
	"UniJIS-UCS2-H",
	"Adobe-Japan1-UCS2",
	"UniGB-UCS2-H",
	"Adobe-GB1-UCS2",
	"UniCNS-UCS2-H",
	"Adobe-CNS1-UCS2",
	"UniKS-UCS2-H",
	"Adobe-Korea1-UCS2",
];

/// The standard font files copied from `pdfjs-dist/standard_fonts/` to
/// `preview-out/pdfjs/standard_fonts/`.
const PDF_STANDARD_FONTS:&[&str] =
	&["FoxitSymbol.pfb", "FoxitDingbats.pfb", "LICENSE_FOXIT"];

/// Bundle every present notebook renderer and preview script under `Base`.
///
/// Returns how many webview bundles and assets were written (an entry whose
/// source is absent is skipped, matching the other extension stages).
///
/// # Errors
///
/// Returns an error when Rolldown fails or writes no output, or when the
/// codicon, KaTeX or pdf.js assets cannot be staged.
pub async fn Fn(Base:&Path) -> Result<usize> {
	// `Paths.Target` is relative to the Rest run's working directory, and
	// Rolldown resolves every entry relative to `CWD`; a relative `CWD` joined
	// with a relative entry repeats the prefix and cannot be resolved. Resolve
	// the root once, exactly as `Extension::Browser::Fn` does for its bundles.
	let Base = std::fs::canonicalize(Base)
		.map_err(|Cause| anyhow!("canonicalize {}: {Cause}", Base.display()))?;

	let Base = super::Compile::Plain_Path(&Base);

	let mut Written = 0usize;

	for Each in ENTRIES {
		let Directory = Base.join(Each.Extension);

		let Module = Directory.join(Each.Source);

		if !Module.is_file() {
			continue;
		}

		let Destination = Directory.join(Each.Destination);

		let mut Aliases:Vec<(String, String)> = Vec::new();

		if let Some(Name) = Each.Alias {
			let Some(Package) =
				crate::Modules::ResolveFrom::Fn(&Directory, Name)
			else {
				return Err(anyhow!(
					"{} webview bundle needs {Name}, which is not installed \
					 in the workspace node_modules or pnpm store",
					Each.Extension
				));
			};

			Aliases.push((
				Name.to_string(),
				Package.to_string_lossy().into_owned(),
			));
		}

		let Format = match Each.Module {
			true => rolldown::OutputFormat::Esm,

			false => rolldown::OutputFormat::Cjs,
		};

		let mut Temporary:Option<std::path::PathBuf> = None;

		if let Some((Specifier, Source)) = Each.Shim {
			let Temp = std::env::temp_dir().join(format!(
				"land-webview-shim-{}-{}.cjs",
				std::process::id(),
				NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
			));

			Hosted::File::WriteAtomicBytes::Fn(&Temp, Source.as_bytes())
				.map_err(|Cause| {
					anyhow!(
						"write webview shim {} for {Specifier}: {Cause}",
						Temp.display()
					)
				})?;

			Aliases.push((
				Specifier.to_string(),
				Temp.to_string_lossy().into_owned(),
			));

			Temporary = Some(Temp);
		}

		let Outcome = super::Browser::Bundle_With(
			&Directory,
			&Module,
			&Destination,
			Some(Format),
			&Aliases,
			&[],
			false,
			&[],
		)
		.await;

		if let Some(Temp) = Temporary {
			let _ = std::fs::remove_file(&Temp);
		}

		Outcome?;

		Written += 1;

		println!(
			"extensions\twebview bundle {}: {} -> {}",
			Each.Extension, Each.Source, Each.Destination
		);
	}

	Written += Assets(&Base)?;

	Written += Mermaid_Webview(&Base).await?;

	Written += PDF_Webview(&Base).await?;

	Ok(Written)
}

/// Stage the static assets the webviews load beside their scripts:
/// `@vscode/codicons`' stylesheet and font under `simple-browser/media/`, and
/// the installed KaTeX stylesheet plus `.woff2` fonts under
/// `markdown-math/notebook-out/`. Returns how many files were written
/// (unchanged files are skipped).
///
/// # Errors
///
/// Returns an error when simple-browser or markdown-math is present but its
/// asset package is not installed or the asset is absent.
pub fn Assets(Base:&Path) -> Result<usize> {
	let mut Written = Codicon_Assets(Base)?;

	Written += Katex_Assets(Base)?;

	Ok(Written)
}

/// Build the grouped `mermaid-markdown-features` webviews into
/// `webview-out/`: the five script entries with shared chunks, the codicon
/// stylesheet entry with its font inlined, and the diagram stylesheet as
/// inlined text in the bundle. Returns how many bundles and assets were
/// written; an extension with no staged preview entry is skipped.
///
/// # Errors
///
/// Returns an error when a preview entry is missing beside a present one,
/// when `@vscode/codicons` or its stylesheet/font is not installed, when
/// `diagramStyles.css` is absent, or when Rolldown fails or writes no entry.
async fn Mermaid_Webview(Base:&Path) -> Result<usize> {
	let Directory = Base.join("mermaid-markdown-features");

	let Present:Vec<bool> = MERMAID_ENTRIES
		.iter()
		.map(|Each| Directory.join(Each.Source).is_file())
		.collect();

	if !Present.iter().any(|Each| *Each) {
		return Ok(0);
	}

	let Missing:Vec<&str> = MERMAID_ENTRIES
		.iter()
		.zip(Present.iter())
		.filter(|(_, Present)| !**Present)
		.map(|(Each, _)| Each.Source)
		.collect();

	if !Missing.is_empty() {
		return Err(anyhow!(
			"mermaid-markdown-features webview sources are missing: {}",
			Missing.join(", ")
		));
	}

	let Some(Package) =
		crate::Modules::ResolveFrom::Fn(&Directory, "@vscode/codicons")
	else {
		return Err(anyhow!(
			"mermaid-markdown-features webview needs @vscode/codicons, which \
			 is not installed in the workspace node_modules or pnpm store"
		));
	};

	let Stylesheet = Package.join("dist").join("codicon.css");

	let Font = Package.join("dist").join("codicon.ttf");

	for Source in [&Stylesheet, &Font] {
		if !Source.is_file() {
			return Err(anyhow!(
				"mermaid-markdown-features webview asset {} is missing from \
				 the installed @vscode/codicons package",
				Source.display()
			));
		}
	}

	let Codicon_CSS = Hosted::Scan::File::Text(&Stylesheet)
		.map_err(|Cause| anyhow!("read {}: {Cause}", Stylesheet.display()))?;

	let Codicon_Font = std::fs::read(&Font)
		.map_err(|Cause| anyhow!("read {}: {Cause}", Font.display()))?;

	let Inlined = Inline_Codicon_Font(&Codicon_CSS, &Codicon_Font);

	let Output = Directory.join(MERMAID_OUTPUT);

	let mut Written = 0usize;

	if Write_If_Changed(&Output.join(MERMAID_STYLESHEET), Inlined.as_bytes())? {
		Written += 1;

		println!(
			"extensions\twebview assets mermaid-markdown-features: \
			 codicon.css -> {MERMAID_OUTPUT}/"
		);
	}

	let Diagram = Directory.join("preview-src/shared/diagramStyles.css");

	let Diagram_CSS = Hosted::Scan::File::Text(&Diagram)
		.map_err(|Cause| anyhow!("read {}: {Cause}", Diagram.display()))?;

	let Diagram_CSS = Inline_Codicon_Import(&Diagram_CSS, &Inlined);

	// Rolldown has no CSS-text loader plugin hook here, so the processed
	// stylesheet is written to a temporary `.css` module and aliased over the
	// `./diagramStyles.css` import; the `.css` module type is Text, so its
	// default export is the stylesheet string upstream's `css-text` plugin
	// returns.
	let Temp = std::env::temp_dir().join(format!(
		"land-webview-diagram-styles-{}-{}.css",
		std::process::id(),
		NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
	));

	Hosted::File::WriteChanged::Fn(&Temp, &Diagram_CSS)
		.map_err(|Cause| anyhow!("write {}: {Cause}", Temp.display()))?;

	let Outcome = Bundle(crate::Bundler::Options::Struct {
		CWD:Some(Directory.clone()),

		Entries:MERMAID_ENTRIES
			.iter()
			.map(|Each| Directory.join(Each.Source))
			.collect(),

		EntryNames:MERMAID_ENTRIES
			.iter()
			.map(|Each| Some(Each.Name.to_string()))
			.collect(),

		OutDir:Some(Output.clone()),

		OutFile:None,

		Format:Some(rolldown::OutputFormat::Esm),

		Platform:Some(rolldown::Platform::Browser),

		Target:Some("es2024".to_string()),

		Minify:true,

		TreeShaking:true,

		External:Vec::new(),

		ExternalBare:false,

		SourceMap:None,

		Alias:vec![(
			"./diagramStyles.css$".to_string(),
			Temp.to_string_lossy().into_owned(),
		)],

		EntryFileNames:Some("[name].js".to_string()),

		Define:Vec::new(),

		ModuleTypes:vec![
			(".css".to_string(), rolldown::ModuleType::Text),
			(".ttf".to_string(), rolldown::ModuleType::Dataurl),
			(".woff".to_string(), rolldown::ModuleType::Dataurl),
			(".woff2".to_string(), rolldown::ModuleType::Dataurl),
		],

		Banner:None,

		KeepNames:false,

		CodeSplitting:Some(true),

		PreserveModules:false,

		PreserveModulesRoot:None,
	})
	.await;

	let _ = std::fs::remove_file(&Temp);

	Outcome.map_err(|Cause| {
		anyhow!(
			"mermaid-markdown-features webview bundle failed for {}: {Cause}",
			Directory.display()
		)
	})?;

	let Names:Vec<&str> =
		MERMAID_ENTRIES.iter().map(|Each| Each.Name).collect();

	for Each in MERMAID_ENTRIES {
		let Built = Output.join(format!("{}.js", Each.Name));

		if !Built.is_file() {
			return Err(anyhow!(
				"mermaid-markdown-features webview entry {} was not written \
				 at {}",
				Each.Name,
				Built.display()
			));
		}

		Written += 1;
	}

	println!(
		"extensions\twebview bundle mermaid-markdown-features: {} -> \
		 {MERMAID_OUTPUT}/",
		Names.join(", ")
	);

	Ok(Written)
}

/// Build the `pdf-preview` webview into `preview-out/`: the preview script,
/// the combined stylesheet the preview HTML links, and the pdf.js worker,
/// CMaps, standard fonts and annotation images the viewer loads. Returns how
/// many files were written; an extension with no staged preview script is
/// skipped.
///
/// # Errors
///
/// Returns an error when `pdfjs-dist` is not installed, when the preview or
/// viewer stylesheet is absent, when a required pdf.js asset is missing, or
/// when Rolldown fails or writes no output.
async fn PDF_Webview(Base:&Path) -> Result<usize> {
	let Directory = Base.join(PDF_EXTENSION);

	let Module = Directory.join(PDF_ENTRY);

	if !Module.is_file() {
		return Ok(0);
	}

	let Some(Package) =
		crate::Modules::ResolveFrom::Fn(&Directory, "pdfjs-dist")
	else {
		return Err(anyhow!(
			"pdf-preview webview needs pdfjs-dist, which is not installed \
			 in the workspace node_modules or pnpm store"
		));
	};

	let Output = Directory.join(PDF_OUTPUT);

	std::fs::create_dir_all(&Output)
		.map_err(|Cause| anyhow!("create {}: {Cause}", Output.display()))?;

	let mut Written = 0usize;

	// Bundle into a temporary sibling and replace `index.js` only after
	// Rolldown wrote a full file, like `Extension::Browser::Bundle_With`.
	let Temp = Output.join(format!(
		".index.tmp-{}-{}.js",
		std::process::id(),
		NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
	));

	let _ = std::fs::remove_file(&Temp);

	if let Err(Cause) = Bundle(crate::Bundler::Options::Struct {
		CWD:Some(Directory.clone()),

		Entries:vec![Module.clone()],

		EntryNames:Vec::new(),

		OutDir:None,

		OutFile:Some(Temp.clone()),

		Format:Some(rolldown::OutputFormat::Esm),

		Platform:Some(rolldown::Platform::Browser),

		Target:Some("es2024".to_string()),

		Minify:true,

		TreeShaking:true,

		// Upstream marks the viewer-control images external; the stylesheet
		// is assembled separately here, so these only keep any script import
		// of such an asset external instead of failing resolution.
		External:vec![
			"*.gif".to_string(),
			"*.png".to_string(),
			"*.svg".to_string(),
		],

		ExternalBare:false,

		SourceMap:None,

		Alias:Vec::new(),

		EntryFileNames:None,

		Define:Vec::new(),

		// The script imports the pdf.js viewer stylesheet and the preview
		// stylesheet for their side effect only; `preview-out/index.css`
		// carries both.
		ModuleTypes:vec![(".css".to_string(), rolldown::ModuleType::Empty)],

		Banner:None,

		KeepNames:false,

		CodeSplitting:None,

		PreserveModules:false,

		PreserveModulesRoot:None,
	})
	.await
	{
		let _ = std::fs::remove_file(&Temp);

		return Err(anyhow!(
			"pdf-preview webview bundle failed for {}: {Cause}",
			Module.display()
		));
	}

	if !Temp.is_file() {
		return Err(anyhow!(
			"pdf-preview webview bundle {}: Rolldown wrote no output",
			Module.display()
		));
	}

	Replace_File(&Temp, &Output.join("index.js"))?;

	Written += 1;

	// The preview HTML links `preview-out/index.css`; the script imports the
	// pdf.js viewer stylesheet first and the preview stylesheet second, so
	// the output concatenates them in that order (no `@import` remains in
	// either source, and the viewer's `url(...)` references stay verbatim).
	let Viewer = Package.join(PDF_VIEWER_STYLESHEET);

	let Preview = Directory.join(PDF_STYLESHEET);

	let mut Stylesheet = Vec::new();

	for Source in [&Viewer, &Preview] {
		Stylesheet.extend_from_slice(
			&std::fs::read(Source).map_err(|Cause| {
				anyhow!("read {}: {Cause}", Source.display())
			})?,
		);

		Stylesheet.push(b'\n');
	}

	if Write_If_Changed(&Output.join("index.css"), &Stylesheet)? {
		Written += 1;
	}

	Written += PDF_Assets(&Package, &Output)?;

	println!(
		"extensions\twebview bundle pdf-preview: {PDF_ENTRY} -> \
		 {PDF_OUTPUT}/index.js, {PDF_OUTPUT}/index.css, pdfjs/ and images/ \
		 assets"
	);

	Ok(Written)
}

/// Copy the pdf.js runtime files the `pdf-preview` webview loads from the
/// installed `pdfjs-dist` package into `Output`:
/// - `build/pdf.worker.min.mjs` -> `pdfjs/pdf.worker.min.mjs`;
/// - the eight CJK `.bcmap` CMaps and `cmaps/LICENSE` -> `pdfjs/cmaps/`;
/// - `standard_fonts/{FoxitSymbol.pfb,FoxitDingbats.pfb,LICENSE_FOXIT}` ->
///   `pdfjs/standard_fonts/`;
/// - `web/images/annotation-*` and `web/images/loading-icon.gif` -> `images/`.
///
/// Returns how many files were written (unchanged files are skipped).
///
/// # Errors
///
/// Returns an error when any required file or the `web/images` directory is
/// missing from the installed package, or when the image selection is empty.
fn PDF_Assets(Package:&Path, Output:&Path) -> Result<usize> {
	let mut Written = 0usize;

	let mut Copy = |Relative:&str, Destination:&str| -> Result<()> {
		let Source = Package.join(Relative);

		if !Source.is_file() {
			return Err(anyhow!(
				"pdf-preview webview asset {} is missing from the installed \
				 pdfjs-dist package",
				Source.display()
			));
		}

		if Copy_If_Changed(&Source, &Output.join(Destination))? {
			Written += 1;
		}

		Ok(())
	};

	Copy(PDF_WORKER, "pdfjs/pdf.worker.min.mjs")?;

	for Name in PDF_CMAPS {
		Copy(
			&format!("cmaps/{Name}.bcmap"),
			&format!("pdfjs/cmaps/{Name}.bcmap"),
		)?;
	}

	Copy("cmaps/LICENSE", "pdfjs/cmaps/LICENSE")?;

	for Name in PDF_STANDARD_FONTS {
		Copy(
			&format!("standard_fonts/{Name}"),
			&format!("pdfjs/standard_fonts/{Name}"),
		)?;
	}

	let Images = Package.join("web/images");

	if !Images.is_dir() {
		return Err(anyhow!(
			"pdf-preview webview asset directory {} is missing from the \
			 installed pdfjs-dist package",
			Images.display()
		));
	}

	let mut Annotation = 0usize;

	let mut Loading = false;

	let mut Entries:Vec<PathBuf> = std::fs::read_dir(&Images)?
		.filter_map(|Each| Each.ok().map(|Each| Each.path()))
		.collect();

	Entries.sort();

	for Source in Entries {
		if !Source.is_file() {
			continue;
		}

		let Some(Name) = Source.file_name().and_then(|Each| Each.to_str())
		else {
			continue;
		};

		if Name == "loading-icon.gif" {
			Loading = true;
		} else if Name.starts_with("annotation-") {
			Annotation += 1;
		} else {
			continue;
		}

		if Copy_If_Changed(&Source, &Output.join("images").join(Name))? {
			Written += 1;
		}
	}

	if Annotation == 0 || !Loading {
		return Err(anyhow!(
			"pdf-preview webview images are missing from the installed \
			 pdfjs-dist package: expected annotation-* and loading-icon.gif \
			 under {}",
			Images.display()
		));
	}

	Ok(Written)
}

/// Run one Rolldown bundle on the blocking pool, turning the bundler's error
/// text into an `anyhow::Error`.
async fn Bundle(Options:crate::Bundler::Options::Struct) -> Result<()> {
	let Bundle_Task = Hosted::Execution::Spawn::Blocking(
		Hosted::Execution::Lane::Enum::Background,
		move || crate::Bundler::Run::Fn(Options),
	)
	.await;

	Bundle_Task
		.await
		.map_err(|Cause| anyhow!("webview bundler task failed: {Cause}"))?
		.map_err(|Cause| anyhow!("rolldown: {Cause}"))
}

/// Move the finished temporary bundle over `Destination`, falling back to a
/// copy when the rename cannot replace it (a viewer holding the file open).
fn Replace_File(Source:&Path, Destination:&Path) -> Result<()> {
	if Destination.exists() {
		std::fs::remove_file(Destination).map_err(|Cause| {
			anyhow!("replace {}: {Cause}", Destination.display())
		})?;
	}

	if let Err(Cause) = std::fs::rename(Source, Destination) {
		match Hosted::File::CopyChanged::Fn(Source, Destination) {
			Ok(_) => {},

			Err(Hosted::File::CopyChanged::Fault::Read { Why, .. })
			| Err(Hosted::File::CopyChanged::Fault::Not_Utf8 { Why, .. })
			| Err(Hosted::File::CopyChanged::Fault::Write { Why, .. }) => {
				return Err(anyhow!(
					"write {}: {Why} (rename failed: {Cause})",
					Destination.display()
				));
			},
		}

		let _ = std::fs::remove_file(Source);
	}

	Ok(())
}

/// Inline the codicon font into its stylesheet: replace every `url(...)`
/// pointing at `codicon.ttf` (with or without a cache-busting query) with a
/// base64 `data:font/ttf` URL, as upstream's esbuild `.ttf: dataurl` loader
/// emits.
fn Inline_Codicon_Font(Stylesheet:&str, Font:&[u8]) -> String {
	let Data = format!("data:font/ttf;base64,{}", Encode_Base64(Font));

	let Ok(Pattern) = Hosted::Regex::Cache::Fn(
		r#"url\(\s*["']?[^)"']*codicon\.ttf[^)"']*["']?\s*\)"#,
	) else {
		return Stylesheet.to_string();
	};

	let Replacement = format!("url(\"{Data}\")");

	Pattern.replace_all(Stylesheet, regex::NoExpand(&Replacement)).into_owned()
}

/// Replace the codicon `@import` of `diagramStyles.css` with the font-inlined
/// codicon stylesheet text, as upstream's `css-text` plugin's nested esbuild
/// does when it bundles the stylesheet.
fn Inline_Codicon_Import(Stylesheet:&str, Codicon:&str) -> String {
	let Ok(Pattern) = Hosted::Regex::Cache::Fn(
		r#"@import\s+(?:url\(\s*)?["']@vscode/codicons/dist/codicon\.css["']\s*\)?\s*;?"#,
	) else {
		return Stylesheet.to_string();
	};

	let Replacement = format!("{Codicon}\n");

	Pattern.replace_all(Stylesheet, regex::NoExpand(&Replacement)).into_owned()
}

/// Standard RFC 4648 base64 with `=` padding, the encoding esbuild's
/// `dataurl` loader uses for the inlined codicon font.
fn Encode_Base64(Data:&[u8]) -> String {
	const ALPHABET:&[u8; 64] =
		b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

	let mut Encoded = String::with_capacity(Data.len().div_ceil(3) * 4);

	for Chunk in Data.chunks(3) {
		let First = Chunk[0];

		let Second = Chunk.get(1).copied().unwrap_or(0);

		let Third = Chunk.get(2).copied().unwrap_or(0);

		Encoded.push(ALPHABET[(First >> 2) as usize] as char);

		Encoded.push(
			ALPHABET[(((First & 0b11) << 4) | (Second >> 4)) as usize] as char,
		);

		if Chunk.len() > 1 {
			Encoded.push(
				ALPHABET[(((Second & 0b1111) << 2) | (Third >> 6)) as usize]
					as char,
			);
		} else {
			Encoded.push('=');
		}

		if Chunk.len() > 2 {
			Encoded.push(ALPHABET[(Third & 0b11_1111) as usize] as char);
		} else {
			Encoded.push('=');
		}
	}

	Encoded
}

/// Write `Bytes` to `Destination` only when they differ from the existing
/// file (or it is absent), creating the destination's parent first.
fn Write_If_Changed(Destination:&Path, Bytes:&[u8]) -> Result<bool> {
	let Written = Hosted::File::WriteChangedBytes::Fn(Destination, Bytes)
		.map_err(|Cause| anyhow!("write {}: {Cause}", Destination.display()))?;

	if Written {
		let _ = Hosted::Scan::Cache::Invalidate_Any(Destination);
	}

	Ok(Written)
}

/// Stage `@vscode/codicons`' stylesheet and font for the simple-browser
/// webview.
fn Codicon_Assets(Base:&Path) -> Result<usize> {
	let Directory = Base.join("simple-browser");

	if !Directory.is_dir() {
		return Ok(0);
	}

	let Some(Package) =
		crate::Modules::ResolveFrom::Fn(&Directory, "@vscode/codicons")
	else {
		return Err(anyhow!(
			"simple-browser webview needs @vscode/codicons, which is not \
			 installed in the workspace node_modules or pnpm store"
		));
	};

	let mut Written = 0usize;

	for Name in ["codicon.css", "codicon.ttf"] {
		let Source = Package.join("dist").join(Name);

		if !Source.is_file() {
			return Err(anyhow!(
				"simple-browser webview asset {} is missing from the \
				 installed @vscode/codicons package",
				Source.display()
			));
		}

		if Copy_If_Changed(&Source, &Directory.join("media").join(Name))? {
			Written += 1;
		}
	}

	if Written > 0 {
		println!(
			"extensions\twebview assets simple-browser: codicon.css, \
			 codicon.ttf -> media/"
		);
	}

	Ok(Written)
}

/// Stage the installed KaTeX stylesheet and fonts beside the bundled
/// `markdown-math/notebook-out/katex.js`, which derives the stylesheet URL
/// from its own module URL (`katex.js` -> `katex.min.css`).
fn Katex_Assets(Base:&Path) -> Result<usize> {
	let Directory = Base.join("markdown-math");

	if !Directory.join("notebook/katex.ts").is_file() {
		return Ok(0);
	}

	let Some(Package) = crate::Modules::ResolveFrom::Fn(&Directory, "katex")
	else {
		return Err(anyhow!(
			"markdown-math notebook renderer needs katex, which is not \
			 installed in the workspace node_modules or pnpm store"
		));
	};

	let Distribution = Package.join("dist");

	let Output = Directory.join("notebook-out");

	let mut Written = 0usize;

	let Stylesheet = Distribution.join("katex.min.css");

	if !Stylesheet.is_file() {
		return Err(anyhow!(
			"markdown-math webview asset {} is missing from the installed \
			 katex package",
			Stylesheet.display()
		));
	}

	if Copy_If_Changed(&Stylesheet, &Output.join("katex.min.css"))? {
		Written += 1;
	}

	let Fonts = Distribution.join("fonts");

	if Fonts.is_dir() {
		for Each in std::fs::read_dir(&Fonts)? {
			let Source = Each?.path();

			if !Source.is_file()
				|| Source.extension().and_then(|Each| Each.to_str())
					!= Some("woff2")
			{
				continue;
			}

			let Some(Name) = Source.file_name().and_then(|Each| Each.to_str())
			else {
				continue;
			};

			if Copy_If_Changed(&Source, &Output.join("fonts").join(Name))? {
				Written += 1;
			}
		}
	}

	if Written > 0 {
		println!(
			"extensions\twebview assets markdown-math: katex.min.css, \
			 fonts/*.woff2 -> notebook-out/"
		);
	}

	Ok(Written)
}

#[cfg(test)]
mod Tests {
	/// Every declared entry is a contained relative path and no extension
	/// declares the same destination twice.
	#[test]
	fn Entries_Are_Distinct_And_Contained() {
		let mut Seen:Vec<(&str, &str)> = Vec::new();

		for Each in super::ENTRIES {
			assert!(!Each.Extension.is_empty());

			for Relative in [Each.Source, Each.Destination] {
				assert!(!Relative.is_empty());

				assert!(!Relative.starts_with('/'));

				assert!(
					!Relative
						.split('/')
						.any(|Segment| Segment.is_empty() || Segment == "..")
				);
			}

			assert!(
				!Seen.contains(&(Each.Extension, Each.Destination)),
				"duplicate webview destination {} in {}",
				Each.Destination,
				Each.Extension
			);

			Seen.push((Each.Extension, Each.Destination));
		}
	}

	/// The Markdown preview entry aliases the `lodash.throttle` devDependency
	/// to the embedded CommonJS throttle shim; no other entry carries a shim.
	#[test]
	fn Markdown_Preview_Entry_Aliases_Throttle_Shim() {
		assert_eq!(
			super::ENTRIES
				.iter()
				.find(|Each| {
					Each.Extension == "markdown-language-features"
						&& Each.Source == "preview-src/index.ts"
				})
				.expect("markdown preview entry")
				.Shim
				.map(|(Specifier, _)| Specifier),
			Some("lodash.throttle")
		);

		assert!(
			super::THROTTLE_SHIM.contains("function Throttle")
				&& super::THROTTLE_SHIM.contains("module.exports = Throttle"),
			"the embedded throttle shim must export the Throttle function"
		);

		for Each in super::ENTRIES {
			if Each.Extension == "markdown-language-features"
				&& Each.Source == "preview-src/index.ts"
			{
				continue;
			}

			assert!(
				Each.Shim.is_none(),
				"{} -> {} must not carry a shim",
				Each.Extension,
				Each.Destination
			);
		}
	}

	/// The grouped `mermaid-markdown-features` build names the five script
	/// entries the manifest and runtime code load, plus the codicon
	/// stylesheet, each a contained flat name with no duplicates; the pdf
	/// constants are contained relative paths and the eight CJK CMaps are
	/// distinct.
	#[test]
	fn Grouped_Entries_Are_Contained_And_Complete() {
		let Names:Vec<&str> =
			super::MERMAID_ENTRIES.iter().map(|Each| Each.Name).collect();

		assert_eq!(
			Names,
			vec![
				"markdown-preview",
				"notebook",
				"markdown-editor",
				"chat",
				"diagram-editor",
			]
		);

		for Each in super::MERMAID_ENTRIES {
			assert!(!Each.Name.is_empty());

			assert!(!Each.Name.contains('/') && !Each.Name.contains('\\'));

			assert!(!Each.Name.contains(".."));

			assert!(Each.Source.starts_with("preview-src/"));

			assert!(
				!Each
					.Source
					.split('/')
					.any(|Segment| Segment.is_empty() || Segment == "..")
			);
		}

		assert_eq!(super::MERMAID_STYLESHEET, "codicon.css");

		assert_eq!(super::PDF_OUTPUT, "preview-out");

		assert_eq!(super::PDF_ENTRY, "preview-src/index.ts");

		for Relative in [
			super::PDF_STYLESHEET,
			super::PDF_VIEWER_STYLESHEET,
			super::PDF_WORKER,
		] {
			assert!(!Relative.is_empty() && !Relative.starts_with('/'));

			assert!(
				!Relative
					.split('/')
					.any(|Segment| Segment.is_empty() || Segment == "..")
			);
		}

		assert_eq!(super::PDF_CMAPS.len(), 8);

		let mut Unique = super::PDF_CMAPS.to_vec();

		Unique.sort_unstable();

		Unique.dedup();

		assert_eq!(Unique.len(), 8, "CMaps must be distinct");

		assert_eq!(super::PDF_STANDARD_FONTS.len(), 3);
	}

	/// Standard base64 with padding, matching esbuild's `dataurl` output.
	#[test]
	fn Encode_Base64_Matches_RFC_4648() {
		for (Input, Expected) in [
			(&b""[..], ""),
			(&b"f"[..], "Zg=="),
			(&b"fo"[..], "Zm8="),
			(&b"foo"[..], "Zm9v"),
			(&b"foob"[..], "Zm9vYg=="),
			(&b"fooba"[..], "Zm9vYmE="),
			(&b"foobar"[..], "Zm9vYmFy"),
		] {
			assert_eq!(super::Encode_Base64(Input), Expected);
		}
	}

	/// The codicon font URL (with its cache-busting query) becomes a
	/// `data:font/ttf;base64` URL and every other rule is preserved.
	#[test]
	fn Inline_Codicon_Font_Replaces_Only_The_Font_URL() {
		let Inlined = super::Inline_Codicon_Font(
			"@font-face {\n\tsrc: \
			url(\"./codicon.ttf?c5a03e48\") format(\"truetype\");\n}\n\
			.codicon{color:red}\n",
			b"font",
		);

		assert!(
			Inlined.contains(
				"src: url(\"data:font/ttf;base64,Zm9udA==\") \
			 format(\"truetype\");"
			),
			"{Inlined}"
		);

		assert!(!Inlined.contains("codicon.ttf"), "{Inlined}");

		assert!(Inlined.contains(".codicon{color:red}"), "{Inlined}");
	}

	/// The codicon `@import` of the diagram stylesheet is replaced by the
	/// font-inlined stylesheet text; the diagram rules follow it.
	#[test]
	fn Inline_Codicon_Import_Replaces_The_Codicon_Import() {
		let Inlined = super::Inline_Codicon_Import(
			"@import '@vscode/codicons/dist/codicon.css';\n\
			.mermaid-wrapper { position: relative; }\n",
			".codicon{}",
		);

		assert!(!Inlined.contains("@import"), "{Inlined}");

		assert_eq!(
			Inlined,
			".codicon{}\n.mermaid-wrapper { position: relative; }\n"
		);
	}

	/// An absent simple-browser/markdown-math tree contributes no assets and
	/// is not an error.
	#[test]
	fn Assets_Skip_Absent_Extensions() {
		let Root = std::env::temp_dir().join(format!(
			"land-webview-assets-{}-{}",
			std::process::id(),
			std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				.map(|Each| Each.as_nanos())
				.unwrap_or(0)
		));

		std::fs::create_dir_all(&Root).expect("create temp root");

		let Written = super::Assets(&Root).expect("absent webview extensions");

		let _ = std::fs::remove_dir_all(&Root);

		assert_eq!(Written, 0);
	}

	/// Absent mermaid-markdown-features and pdf-preview preview sources are
	/// skipped without touching the output folders or requiring their
	/// packages.
	#[tokio::test]
	async fn Grouped_Webviews_Skip_Absent_Extensions() {
		let Root = std::env::temp_dir().join(format!(
			"land-webview-grouped-absent-{}-{}",
			std::process::id(),
			std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				.map(|Each| Each.as_nanos())
				.unwrap_or(0)
		));

		std::fs::create_dir_all(Root.join("mermaid-markdown-features"))
			.expect("mermaid directory");

		std::fs::create_dir_all(Root.join("pdf-preview"))
			.expect("pdf directory");

		assert_eq!(
			super::Mermaid_Webview(&Root)
				.await
				.expect("absent mermaid preview sources"),
			0
		);

		assert_eq!(
			super::PDF_Webview(&Root)
				.await
				.expect("absent pdf preview sources"),
			0
		);

		assert!(!Root.join("mermaid-markdown-features/webview-out").exists());

		assert!(!Root.join("pdf-preview/preview-out").exists());

		let _ = std::fs::remove_dir_all(&Root);
	}

	/// Present simple-browser and markdown-math trees stage their assets once
	/// (codicon.css/ttf and katex.min.css + `.woff2` fonts only), and a second
	/// pass is a write-if-changed no-op.
	#[test]
	fn Assets_Copy_Codicon_And_Katex_Once() {
		let Root = std::env::temp_dir().join(format!(
			"land-webview-present-{}-{}",
			std::process::id(),
			std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				.map(|Each| Each.as_nanos())
				.unwrap_or(0)
		));

		let Codicons = Root.join("node_modules/@vscode/codicons");

		std::fs::create_dir_all(Codicons.join("dist")).expect("codicons dist");

		std::fs::write(Codicons.join("package.json"), "{}").expect("manifest");

		std::fs::write(Codicons.join("dist/codicon.css"), ".codicon{}")
			.expect("codicon css");

		std::fs::write(Codicons.join("dist/codicon.ttf"), b"font")
			.expect("codicon font");

		let Katex = Root.join("node_modules/katex");

		std::fs::create_dir_all(Katex.join("dist/fonts")).expect("katex dist");

		std::fs::write(Katex.join("package.json"), "{}")
			.expect("katex manifest");

		std::fs::write(Katex.join("dist/katex.min.css"), ".katex{}")
			.expect("katex css");

		std::fs::write(
			Katex.join("dist/fonts/KaTeX_Main-Regular.woff2"),
			b"woff2",
		)
		.expect("katex font");

		std::fs::write(Katex.join("dist/fonts/LICENSE"), b"license")
			.expect("katex license");

		std::fs::create_dir_all(Root.join("simple-browser"))
			.expect("simple-browser");

		std::fs::create_dir_all(Root.join("markdown-math/notebook"))
			.expect("markdown-math");

		std::fs::write(
			Root.join("markdown-math/notebook/katex.ts"),
			"export {};",
		)
		.expect("katex source");

		assert_eq!(super::Assets(&Root).expect("stage assets"), 4);

		assert_eq!(
			std::fs::read(Root.join("simple-browser/media/codicon.css"))
				.expect("copied css"),
			b".codicon{}"
		);

		assert_eq!(
			std::fs::read(Root.join("simple-browser/media/codicon.ttf"))
				.expect("copied font"),
			b"font"
		);

		assert_eq!(
			std::fs::read(
				Root.join("markdown-math/notebook-out/katex.min.css")
			)
			.expect("copied katex css"),
			b".katex{}"
		);

		assert!(
			Root.join(
				"markdown-math/notebook-out/fonts/KaTeX_Main-Regular.woff2"
			)
			.is_file()
		);

		assert!(
			!Root.join("markdown-math/notebook-out/fonts/LICENSE").exists()
		);

		assert_eq!(super::Assets(&Root).expect("second stage"), 0);

		let _ = std::fs::remove_dir_all(&Root);
	}
}

use std::path::{Path, PathBuf};

use anyhow::{Result, anyhow};

use super::Browser::Copy_If_Changed;

static NEXT:std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
