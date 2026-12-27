//! # Extension::Webview: bundle the declared notebook renderer and preview scripts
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
//!     `notebook-out/index.js` (the markdown-it renderer the notebook
//!     renderers extend);
//!   - `markdown-math/notebook/katex.ts` -> `notebook-out/katex.js` (the
//!     KaTeX notebook renderer, with `katex` aliased to the installed KaTeX
//!     package), plus `katex.min.css` and its `.woff2` fonts under
//!     `notebook-out/`;
//!   - `markdown-language-features/preview-src/index.ts` -> `media/index.js`
//!     and `simple-browser/preview-src/index.ts` -> `media/index.js` (the
//!     custom-editor preview scripts).
//! - `Assets(Base:&Path) -> Result<usize>`: copies the `@vscode/codicons`
//!   stylesheet and font into `simple-browser/media/`, the two files its
//!   webview HTML loads beside `media/index.js`, and the installed KaTeX
//!   stylesheet and fonts into `markdown-math/notebook-out/`.
//! - Notebook renderer and preview scripts are emitted as ES modules; the
//!   notebook serializer worker is emitted as CommonJS because the browser
//!   serializer constructs it with `new Worker(url)`, a classic worker script.
//! - Refuses a Rolldown failure, a missing output file, or a missing
//!   `@vscode/codicons`/`katex` package as an error instead of leaving a
//!   declared entrypoint absent.
//!
//! ## Limits
//!
//! - Only the entries listed above are produced. The upstream `esbuild.webview`
//!   products that need extra asset loaders, code splitting or plugin steps
//!   (`pdf-preview` pdf.js assets, `mermaid-markdown-features` webview-out
//!   bundles) are not produced here; those extensions stay excluded or ship
//!   only their per-file `out/` entry.
//! - Bundles are rebuilt on every compile run, like `Extension::Browser`.
//! - `simple-browser`'s codicon stylesheet is copied verbatim beside its font
//!   instead of inlining the font as a data URL; the relative `url(...)` the
//!   stylesheet already uses resolves to the copied font.
//! - `markdown-math` bundles the KaTeX the workspace installs (`katex`), not
//!   the nested copy `@vscode/markdown-it-katex` pins; the renderer only calls
//!   `renderToString` and loads `katex.min.css`/fonts, which both distributions
//!   provide.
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
}

/// The webview entries this product produces, in emission order.
const ENTRIES:&[Entry] = &[
	Entry {
		Extension:"notebook-renderers",

		Source:"src/index.ts",

		Destination:"renderer-out/index.js",

		Module:true,

		Alias:None,
	},
	Entry {
		Extension:"ipynb",

		Source:"notebook-src/cellAttachmentRenderer.ts",

		Destination:"notebook-out/cellAttachmentRenderer.js",

		Module:true,

		Alias:None,
	},
	Entry {
		Extension:"ipynb",

		Source:"out/notebookSerializerWorker.web.js",

		Destination:"dist/browser/notebookSerializerWorker.js",

		Module:false,

		Alias:None,
	},
	Entry {
		Extension:"markdown-language-features",

		Source:"notebook/index.ts",

		Destination:"notebook-out/index.js",

		Module:true,

		Alias:None,
	},
	Entry {
		Extension:"markdown-math",

		Source:"notebook/katex.ts",

		Destination:"notebook-out/katex.js",

		Module:true,

		Alias:Some("katex"),
	},
	Entry {
		Extension:"markdown-language-features",

		Source:"preview-src/index.ts",

		Destination:"media/index.js",

		Module:true,

		Alias:None,
	},
	Entry {
		Extension:"simple-browser",

		Source:"preview-src/index.ts",

		Destination:"media/index.js",

		Module:true,

		Alias:None,
	},
];

/// Bundle every present notebook renderer and preview script under `Base`.
///
/// Returns how many webview bundles were written (an entry whose source is
/// absent is skipped, matching the other extension stages).
///
/// # Errors
///
/// Returns an error when Rolldown fails or writes no output, or when the
/// codicon or KaTeX assets cannot be staged.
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
			let Some(Package) = crate::Modules::ResolveFrom::Fn(&Directory, Name)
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

		super::Browser::Bundle_With(
			&Directory,
			&Module,
			&Destination,
			Some(Format),
			&Aliases,
			&[],
			false,
			&[],
		)
		.await?;

		Written += 1;

		println!(
			"extensions\twebview bundle {}: {} -> {}",
			Each.Extension, Each.Source, Each.Destination
		);
	}

	Written += Assets(&Base)?;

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

			let Some(Name) =
				Source.file_name().and_then(|Each| Each.to_str())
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

		std::fs::write(Katex.join("package.json"), "{}").expect("katex manifest");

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
			!Root
				.join("markdown-math/notebook-out/fonts/LICENSE")
				.exists()
		);

		assert_eq!(super::Assets(&Root).expect("second stage"), 0);

		let _ = std::fs::remove_dir_all(&Root);
	}
}

use std::path::Path;

use anyhow::{Result, anyhow};

use super::Browser::Copy_If_Changed;
