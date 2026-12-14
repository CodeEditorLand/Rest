//! # Server: compile the VS Code server tree, then place what it runs with
//!
//! ## What this is
//!
//! One verb that owns the whole server product: the compile of the dependency's
//! TypeScript into `out/`, and the placements the server needs beside it -
//! extensions, the product and package descriptors, and the entry that sets
//! `globalThis._VSCODE_FILE_ROOT`.
//!
//! ## Why it exists
//!
//! The same facts used to be spread across a shell script, a JSON config and a
//! set of CLI flags: the input root here, the output root there, the exclusion
//! list in a quoted argument, the placements in a document parsed back in. A
//! mutation keeps them together, so the paths a server build requires are
//! readable in one place, checked by the compiler, and cannot drift from each
//! other - the layout is a fact about this product, not about the build that
//! happens to invoke it.
//!
//! The layout is upstream's `resources/app`: the code lives in `out/`, so
//! `_VSCODE_FILE_ROOT` is `<root>/out`, and `extensions/`, `product.json` and
//! `package.json` sit beside it - which is where the server's
//! `/oss-dev/static/out/` mount and its `../extensions` scan both look.
//!
//! ## What it refuses
//!
//! - A compile that does not fail the run: the placements are not attempted
//!   when the compile errors.
//! - A second layout: `Dependency` and `Root` are the only paths here, and
//!   `Artifact::Server` derives its destinations from the same `Root`.
//!
//! ## Schema index
//!
//! `Server` declares the operation and its two relations, the compile and the
//! placement.

use lightningcss::stylesheet::{ParserOptions, PrinterOptions, StyleSheet};
use lightningcss::values::url::Url as CssUrl;
use lightningcss::visit_types;
use lightningcss::visitor::{Visit, VisitTypes, Visitor};

use crate::{Artifact, Compiler, Configuration::Compile::Struct as Compile, Extensions};

/// The dependency the server is built from, relative to the build's working
/// directory (`Element/Output`).
const Dependency:&str = "../../Dependency/Microsoft/Dependency/Editor";

/// The tree the node server runs from.
///
/// Rest's own package, at the product path: `Element/Rest/Target/Microsoft/VSCode`.
/// The product segment is kept (it names what the tree is); the package it sits
/// in is Rest's, so the state machine stays one-directional - Rest writes here
/// and hands the tree on, and nothing reads a sibling Element's `Target`.
const Root:&str = "../Rest/Target/Microsoft/VSCode";

/// The capability this build realises.
///
/// A closed set, because a product is a decision and not a spelling. `Server`
/// produces a tree a node process serves: the workbench pair plus
/// `server.main.js`, with `serve.js` as the entry and node's own IPC. `Static`
/// produces a tree a webview serves from disk, where the shell owns IPC and
/// nothing runs a server, so `serve.js` is not placed at all.
///
/// Everything else is shared - the compile, the carry, the strip, the generated
/// `nls.messages.js` and stylesheet bundle, the extension manifest, the
/// exclusion closure - so a product selects behaviour, never a second pipeline.
///
/// An unknown spelling is refused rather than defaulted: a build that silently
/// falls back to the wrong product produces a tree that looks right and cannot
/// boot, which is the failure mode that costs the most to diagnose.
pub fn Product() -> &'static str {
	match std::env::var("Product").as_deref() {
		Ok("Static") => "Static",

		Ok("Server") | Ok("") | Err(_) => "Server",

		Ok(Other) => {
			eprintln!("refused\tProduct={} (expected Server or Static)", Other);

			std::process::exit(1);
		},
	}
}

/// The fragments the compile skips.
/// `/test/` rather than `test`: the matcher is a substring of the full path, so
/// a bare `test` would also swallow `latest/`. The test corpus is half of the
/// code tree - 100 MB of 210 - and none of it belongs in a served product.
const Exclude:&[&str] = &["node_modules", ".d.ts", "/test/"];

/// Compile the server, then realise the tree it runs with.
pub async fn Fn() -> anyhow::Result<()> {
	// `Clean` wipes the derived tree before it is written.
	//
	// It belongs here rather than in a shell script for the reason the old
	// script learned the hard way: a tree that is only ever added to becomes a
	// union of generations, so a file that left the source survives into every
	// later build and a placement that stops happening leaves its output
	// behind. Measured consequence of the additive-only behaviour: nine
	// extensions the exclusion family drops were still on disk, indistinguishable
	// from ones the build had just placed.
	//
	// A wipe is not a backup and nothing is copied aside: `Clean` means "the
	// tree is a function of this run", so the only way to check a derivation is
	// to delete what it produced.
	if std::env::var("Clean").as_deref() == Ok("true") && std::path::Path::new(Root).exists() {
		println!("clean\t{}", Root);

		std::fs::remove_dir_all(Root)?;
	}

	let Options = Compile {
		Entry: vec![vec![format!("{}/src", Dependency)]],

		Separator: std::path::MAIN_SEPARATOR,

		Pattern: ".ts".to_string(),

		Exclude: Exclude.iter().map(|Each| Each.to_string()).collect(),

		Config: Default::default(),

		Output: format!("{}/out", Root),

		// VS Code compatibility: false keeps the assignment form for class
		// fields.
		UseDefineForClassFields: false,
	};

	Compiler::Run::Fn(Options, true).await?;

	let Packages = Dependencies(&format!("{}/out", Root))?;

	println!(
		"dependencies	{} runtime package(s) referenced by the tree",
		Packages.len()
	);

	for (Name, Version) in &Packages {
		println!("	{}@{}", Name, Version);
	}

	let Assets = Carry(&format!("{}/src", Dependency), &format!("{}/out", Root))?;

	let Stripped = Strip(&format!("{}/out", Root))?;

	Generated()?;

	println!(
		"carried	{} asset(s) · stripped {} module(s) · bundle written",
		Assets, Stripped
	);

	Artifact::Server::Fn()?;

	// After the placements: the manifest describes the extensions that are
	// now in the tree, so it is derived from the tree this run produced.
	Extensions::Fn()
}

/// The runtime packages the compiled tree actually references.
///
/// The set is derived, not maintained: it is the intersection of what the
/// dependency's own `package.json` declares and what the compiled modules
/// mention as a specifier. The hand-list this replaces (`DefaultPackages` in
/// `Plugin/Copy/Copy/Node/Modules.ts`) was eleven names kept in step by hand,
/// which is why the build failed the moment one of them was not installed.
fn Dependencies(Out:&str) -> anyhow::Result<Vec<(String, String)>> {
	let Manifest = std::fs::read_to_string(format!("{}/package.json", Dependency))?;

	let Parsed:serde_json::Value = serde_json::from_str(&Manifest)?;

	let Declared = Parsed
		.get("dependencies")
		.and_then(|Each| Each.as_object())
		.ok_or_else(|| anyhow::anyhow!("no `dependencies` in {}/package.json", Dependency))?;

	let mut Referenced:std::collections::BTreeMap<String, String> = Default::default();

	for Each in walkdir::WalkDir::new(format!("{}/vs", Out)) {
		let Entry = match Each {
			Ok(Each) => Each,

			Err(_) => continue,
		};

		if !Entry.file_type().is_file()
			|| Entry.path().extension().map_or(true, |Each| Each != "js")
		{
			continue;
		}

		let Text = std::fs::read_to_string(Entry.path())?;

		// The specifiers come from the AST, not from matching a package name
		// against the file's text: a name that appears in a comment, a string
		// or an unrelated table is not a dependency, and a specifier reaching
		// into a subpath (`@scope/pkg/sub`) still names the package.
		for Specifier in crate::Reach::Specifiers(&Text, Entry.path()) {
			let Name = match Package(&Specifier) {
				Some(Each) => Each,

				None => continue,
			};

			if let Some(Version) = Declared.get(&Name) {
				Referenced.insert(Name, Version.as_str().unwrap_or_default().to_string());
			}
		}
	}

	Ok(Referenced.into_iter().collect())
}

/// The package a specifier names, or `None` for a relative or absolute path.
fn Package(Specifier:&str) -> Option<String> {
	if Specifier.starts_with('.') || Specifier.starts_with('/') {
		return None;
	}

	let Parts:Vec<&str> = Specifier.split('/').collect();

	match Parts.first() {
		Some(Each) if Each.starts_with('@') => match Parts.get(1) {
			Some(Second) => Some(format!("{}/{}", Each, Second)),

			None => None,
		},

		Some(Each) if !Each.is_empty() => Some(Each.to_string()),

		_ => None,
	}
}

/// Copy every non-code file from the source tree into the output tree.
///
/// The compile writes `.ts` and nothing else, so without this the tree ships no
/// stylesheets, no `codicon.ttf`, no images and no `.html` - the workbench loads
/// and shows no icons, because the font its CSS points at does not exist. This
/// is the asset half of the build, and it belongs to the same mutation as the
/// compile that produces the half it complements.
fn Carry(From:&str, To:&str) -> anyhow::Result<usize> {
	let mut Carried = 0usize;

	for Each in walkdir::WalkDir::new(From) {
		let Entry = match Each {
			Ok(Each) => Each,

			Err(_) => continue,
		};

		if !Entry.file_type().is_file() {
			continue;
		}

		let Relative = match Entry.path().strip_prefix(From) {
			Ok(Each) => Each,

			Err(_) => continue,
		};

		let Text = Relative.to_string_lossy();

		// The compile's own exclusions, so the halves describe one set of
		// inputs: a test fixture is not shipped just because it is a `.png`.
		if Text.contains("node_modules") || Text.contains("/test/") || Text.ends_with(".ts") {
			continue;
		}

		let Target = std::path::Path::new(To).join(Relative);

		if let Some(Parent) = Target.parent() {
			std::fs::create_dir_all(Parent)?;
		}

		std::fs::copy(Entry.path(), &Target)?;

		Carried += 1;
	}

	Ok(Carried)
}

/// Rewrite the relative `url(...)` references in a stylesheet so they still
/// resolve from the bundle's location.
///
/// A sheet at `vs/base/browser/ui/codicons/codicon/codicon.css` says
/// `url("./codicon.ttf")`, meaning its own directory. Concatenated into
/// `vs/code/browser/workbench/workbench.css`, that same text means a font in
/// the workbench directory - so every icon in the product points at a file that
/// is not there.
///
/// The rewriting is a lightningcss visitor over the parsed stylesheet, not a
/// scan for the characters `url(`: only the parser knows which `url()` is a
/// value, which is inside a comment or a string, and how a quoted or escaped
/// url is delimited. Absolute and data URLs are left alone.
fn Rewrite(Body:&str, Prefix:&str) -> anyhow::Result<String> {
	let mut Sheet = StyleSheet::parse(Body, ParserOptions::default())
		.map_err(|Cause| anyhow::anyhow!("CSS parse error: {}", Cause))?;

	Sheet
		.visit(&mut Prefixer {
			Prefix:Prefix.to_string(),
		})
		.map_err(|Cause| anyhow::anyhow!("CSS visit error: {}", Cause))?;

	let Printed = Sheet
		.to_css(PrinterOptions::default())
		.map_err(|Cause| anyhow::anyhow!("CSS print error: {}", Cause))?;

	Ok(Printed.code)
}

/// Prefixes every relative `url()` with the bundle-relative path.
struct Prefixer {
	Prefix:String,
}

impl<'i> Visitor<'i> for Prefixer {
	type Error = std::convert::Infallible;

	fn visit_types(&self) -> VisitTypes {
		visit_types!(URLS)
	}

	fn visit_url(&mut self, Url:&mut CssUrl<'i>) -> Result<(), Self::Error> {
		let Text = Url.url.as_ref();

		let Absolute = Text.starts_with("data:")
			|| Text.starts_with("http")
			|| Text.starts_with('/');

		if !Absolute {
			Url.url = format!("{}{}", self.Prefix, Text.trim_start_matches("./")).into();
		}

		Ok(())
	}
}

/// The stylesheet bundle's own path, so the walk can exclude it.
fn BundlePath(Out:&str) -> std::path::PathBuf {
	std::path::Path::new(Out).join("vs/code/browser/workbench/workbench.css")
}

/// The relative path from one directory to another, with a trailing slash.
fn Prefix(From:&std::path::Path, To:&std::path::Path) -> String {
	let A:Vec<_> = From.components().collect();

	let B:Vec<_> = To.components().collect();

	let Shared = A.iter().zip(B.iter()).take_while(|(X, Y)| X == Y).count();

	let mut Out = String::new();

	for _ in Shared..A.len() {
		Out.push_str("../");
	}

	for Each in &B[Shared..] {
		Out.push_str(&Each.as_os_str().to_string_lossy());

		Out.push('/');
	}

	match Out.is_empty() {
		true => "./".to_string(),

		false => Out,
	}
}

/// Rewrite the side-effect CSS imports the browser cannot load.
///
/// 594 compiled modules carry `import "./x.css"`. In a browser that is a module
/// script fetching a stylesheet, which the HTML spec refuses - "Expected a
/// JavaScript-or-Wasm module script but the server responded with a MIME type
/// of text/css" - and the module graph stops there: the page loads and the
/// workbench never mounts. `Strip::Css` rewrites each one into the optional
/// `window._LOAD_CSS_WORKER?.(...)` call, which is a no-op in this tree because
/// the stylesheets ship as one linked bundle (`Generated`).
///
/// This is the pipeline owning the build: upstream gets the same result from a
/// bundler step that needs the dependency's own `node_modules`, which a clean
/// clone does not have.
fn Strip(Out:&str) -> anyhow::Result<usize> {
	let mut Changed = 0usize;

	for Each in walkdir::WalkDir::new(format!("{}/vs", Out)) {
		let Entry = match Each {
			Ok(Each) => Each,

			Err(_) => continue,
		};

		if !Entry.file_type().is_file()
			|| Entry.path().extension().map_or(true, |Each| Each != "js")
		{
			continue;
		}

		let Text = std::fs::read_to_string(Entry.path())?;

		let Rewritten = crate::Strip::Css(&Text, &Entry.path().display().to_string())
			.map_err(|Each| anyhow::anyhow!("{}: {}", Entry.path().display(), Each.join("; ")))?;

		match Rewritten {
			Some(New) => {
				std::fs::write(Entry.path(), New)?;

				Changed += 1;
			},

			None => {},
		}
	}

	Ok(Changed)
}

/// Write the two artefacts upstream's gulp build produces and the compile
/// cannot: the NLS message bundle the workbench page loads as a module script,
/// and the stylesheet bundle that page links.
///
/// Both are derivable from the tree - the message bundle is the empty English
/// set, and the stylesheet bundle is the tree's own stylesheets concatenated in
/// path order - so neither needs a package manager, and both are written every
/// run, which keeps them a fixed point of the inputs.
///
/// Without them the page loads and the workbench never mounts: the missing
/// module script aborts the graph, and the missing stylesheet leaves every part
/// unstyled. Measured on a served tree: `/oss-dev/static/out/nls.messages.js`
/// and `/oss-dev/static/out/vs/code/browser/workbench/workbench.css` both
/// answered 404 with `text/plain`.
fn Generated() -> anyhow::Result<()> {
	let Out = format!("{}/out", Root);

	let Messages = format!("{}/nls.messages.js", Out);

	std::fs::write(
		&Messages,
		"// Generated by Rest::Server: the English message bundle.\n\
		 globalThis._VSCODE_NLS_MESSAGES = [];\n",
	)?;

	let mut Sheets:Vec<std::path::PathBuf> = walkdir::WalkDir::new(format!("{}/vs", Out))
		.into_iter()
		.filter_map(|Each| Each.ok())
		.filter(|Each| {
			Each.file_type().is_file()
				&& Each.path().extension().is_some_and(|Each| Each == "css")
		})
		.map(|Each| Each.path().to_path_buf())
		// The bundle is one of the tree's stylesheets by the time this runs
		// again, so without this it is concatenated into itself and every
		// run grows the file and duplicates its `@font-face` blocks - the
		// sheet count crept 560 -> 561 -> 565 across runs, and the stale
		// `url("./codicon.ttf")` text it carried made two of the three
		// codicon faces fail to load.
		.filter(|Each| Each != &BundlePath(&Out))
		.collect();

	// Path order, so the bundle is a function of the tree and not of the walk.
	Sheets.sort();

	let mut Bundle = String::new();

	let Home = std::path::Path::new(&Out).join("vs/code/browser/workbench");

	for Each in &Sheets {
		let Text = std::fs::read_to_string(Each)?;

		let Directory = Each.parent().unwrap_or(std::path::Path::new("."));

		Bundle.push_str(&format!("\n/* {} */\n", Each.display()));

		Bundle.push_str(&Rewrite(&Text, &Prefix(&Home, Directory))?);
	}

	std::fs::write(BundlePath(&Out), Bundle)?;

	println!(
		"generated	nls.messages.js	{} stylesheet(s) bundled",
		Sheets.len()
	);

	Ok(())
}
