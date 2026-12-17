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
//! - A second layout: both trees are named once, in `Layout`, and
//!   `Artifact::Server` derives its destinations from the same `Target`.
//!
//! ## Schema index
//!
//! `Server` declares the operation and its two relations, the compile and the
//! placement.

use bbtree::unsync::BBTreeMap;
use lightningcss::{
	stylesheet::{ParserOptions, PrinterOptions, StyleSheet},
	values::url::Url as CssUrl,
	visit_types,
	visitor::{Visit, VisitTypes, Visitor},
};

use crate::{Artifact, Compiler, Configuration, Extensions, Layout};

/// The capability this build realises, read from the `Product` gate.
///
/// The set and its refusal live in `Flavor`, so a comparison against a spelling
/// is no longer how a caller asks what it is building.
pub fn Product() -> crate::Flavor::Enum {
	crate::Flavor::Enum::Parse(&R!(std::env::var("Product") |> Default))
}

/// The fragments the compile skips.
/// `/test/` rather than `test`: the matcher is a substring of the full path, so
/// a bare `test` would also swallow `latest/`. The test corpus is half of the
/// code tree - 100 MB of 210 - and none of it belongs in a served product.
const Exclude:&[&str] = &["node_modules", ".d.ts", "/test/"];

/// Compile the server, then realise the tree it runs with.
pub async fn Fn() -> anyhow::Result<()> {
	// `Clean` makes the tree a function of this run. Additive-only builds keep
	// files the source dropped, and then a placement that stopped happening is
	// indistinguishable from one that just ran.
	// Print the ambient gate state. `Disable` is read by the transform pass
	// downstream, not by Rest: a zero from a gated pass is evidence about the
	// flag, never about the pass.
	// Read once each: a gate printed and a gate acted on must be the same
	// value, and two reads of one fact is how a log and a behaviour drift.
	let Clean = Flag!("Clean");

	let Disable = Flag!("Disable");

	// The one switch for source maps in the tree Rest hands on: on writes a
	// `.map` beside each module and the comment that points at it; off writes
	// neither and `Strip::SourceMap` removes any stale comment.
	let SourceMaps = Flag!("SourceMaps");

	println!(
		"gates	Product={}	Clean={}	Disable={}	SourceMaps={}{}",
		Product().As_str(),
		Clean,
		Disable,
		SourceMaps,
		match Disable {
			true => " (ambient: downstream transforms skipped - vanilla tree)",

			false => " (ambient: Rest does not act on this)",
		}
	);

	let Paths = Layout::Default::Fn();

	// The pinned upstream declaration, read for the profile receipt below.
	// It is not inherited wholesale yet: target and module are Rest's
	// defaults plus the gates, and the difference is printed, not hidden.
	let Declared =
		Configuration::Effective::Fn(std::path::Path::new(&Paths.Dependency));

	let Final = Paths.Target;

	let Staging = Layout::Default::Staging;

	let Previous = Layout::Default::Previous;

	// A swap interrupted between its two renames leaves the previous tree under
	// `Previous` and nothing at `Final`: put it back before starting.
	Recover(Final, Previous)?;

	// Every build starts from a clean staging root. When `Clean` is off the
	// previous tree is copied in first, so an additive build keeps what earlier
	// runs left - the same meaning the gate always had, without touching the
	// live tree.
	if std::path::Path::new(Staging).exists() {
		std::fs::remove_dir_all(Staging)?;
	}

	if !Clean && std::path::Path::new(Final).exists() {
		Copy_Tree(std::path::Path::new(Final), std::path::Path::new(Staging))?;
	}

	// All phases write to the staging root; nothing touches `Final` until the
	// swap.
	let Paths = Layout::Struct { Target:Staging, ..Paths };

	let mut Options = Configuration::Compile::Struct::Fn(
		vec![vec![Join!(Paths.Dependency, Paths.Source)]],
		R!(Texted_List(Exclude)),
		Join!(Paths.Target, Paths.Out),
	);

	// Connect declared -> carried: the compiler options inherit the pinned
	// tsconfig where it is present, and the gate is the one explicit override.
	Options.Config = match &Declared {
		Some(Each) => Configuration::Compiler::Struct::From(Each),

		None => Configuration::Compiler::Struct::default(),
	};

	Options.Config.SourceMap = SourceMaps;

	match &Declared {
		Some(Each) => {
			let Target = Configuration::Effective::Resolve(
				Each.Target.clone(),
				Some(Options.Config.Target.clone()),
				&Options.Config.Target,
			);

			let Module = Configuration::Effective::Resolve(
				Each.Module.clone(),
				Some(Options.Config.Module.clone()),
				&Options.Config.Module,
			);

			println!(
				"profile	target={} ({:?})	module={} ({:?})	moduleFormat={}	\
				 sourceMap={} (declared {})	comments={} (declared \
				 removeComments {})",
				Target.Value,
				Target.Origin,
				Module.Value,
				Module.Origin,
				Options.Config.ModuleFormat.As_str(),
				Options.Config.SourceMap,
				match Each.SourceMap {
					Some(Value) => Value.to_string(),

					None => String::from("undeclared"),
				},
				Options.Config.Comments,
				match Each.RemoveComments {
					Some(Value) => Value.to_string(),

					None => String::from("undeclared"),
				},
			);
		},

		None => {
			println!("profile	no pinned tsconfig at {}", Paths.Dependency);
		},
	}

	Compiler::Run::Fn(Options, true).await?;

	let Out = Join!(Paths.Target, Paths.Out);

	let Source = Join!(Paths.Dependency, Paths.Source);

	let Packages = Dependencies(&Paths, &Out)?;

	println!(
		"dependencies	{} runtime package(s) referenced by the tree",
		Packages.len()
	);

	for (Name, Version) in &Packages {
		println!("	{}@{}", Name, Version);
	}

	// Each phase is timed where it runs. These run one after another on one
	// thread, so the spans are additive - unlike the per-file compile, whose
	// sum counts every worker at once.
	let CarryStarted = std::time::Instant::now();

	let Assets = Carry(&Source, &Out, Exclude)?;

	let CarrySpan = CarryStarted.elapsed();

	let StripStarted = std::time::Instant::now();

	// The transform family runs here, live: the additive set that used to be
	// Output's plugin pipeline. Substitutions stay empty until their provider
	// modules ship in the tree (`Substitute::Contract::Registry` declares the
	// set and `Witness` checks the upstream shapes), so what runs is the CSS
	// import strip the workbench needs to mount (594 modules carry
	// `import "./x.css"`, which a browser refuses as a module script), the
	// node_modules replacement, the static-block and worker-URL rewrites, the
	// icons and output-folder rewrites, and the dangling source-map comment
	// guard. A refused module is left as compiled and reported by name.
	let Realised = crate::Apply::Configured(
		std::path::Path::new(&Out),
		&[],
		false,
		&[],
		&[],
		&[],
		&[],
	);

	let Stripped = Realised.Written.len();

	for Each in &Realised.Refused {
		println!("refused	{}: {}", Each.Module, Each.Reason);
	}

	let StripSpan = StripStarted.elapsed();

	let GenerateStarted = std::time::Instant::now();

	Generated(&Paths)?;

	let GenerateSpan = GenerateStarted.elapsed();

	println!(
		"carried	{} asset(s) · stripped {} module(s) · bundle written",
		Assets, Stripped
	);

	let PlaceStarted = std::time::Instant::now();

	Artifact::Server::Fn(&Paths)?;

	let PlaceSpan = PlaceStarted.elapsed();

	// After the placements: the manifest describes the extensions that are
	// now in the tree, so it is derived from the tree this run produced.
	let ManifestStarted = std::time::Instant::now();

	Extensions::Fn(&Paths)?;

	let ManifestSpan = ManifestStarted.elapsed();

	// Then their entry points: 8 of 21 are per-file `out/` targets this
	// compiler produces; the 13 bundled ones are counted, not guessed at.
	let ExtensionStarted = std::time::Instant::now();

	let ExtensionOutcome = Extensions::Compile(&Paths).await;

	let ExtensionSpan = ExtensionStarted.elapsed();

	println!(
		"phases	carry {:?} · strip {:?} · generate {:?} · place {:?} · \
		 manifest {:?} · extensions {:?}",
		CarrySpan,
		StripSpan,
		GenerateSpan,
		PlaceSpan,
		ManifestSpan,
		ExtensionSpan
	);

	ExtensionOutcome?;

	// Only now, with every phase green, does the new tree replace the old one.
	Swap(Final, Staging, Previous)?;

	Ok(())
}

/// Copy one tree to another, creating directories as it goes.
///
/// Used only to seed the staging root for an additive (`Clean=false`) build.
fn Copy_Tree(From:&std::path::Path, To:&std::path::Path) -> anyhow::Result<()> {
	for Each in walkdir::WalkDir::new(From) {
		let Entry = Each?;

		let Relative = Entry.path().strip_prefix(From)?;

		let Target = To.join(Relative);

		if Entry.file_type().is_dir() {
			std::fs::create_dir_all(&Target)?;
		} else if Entry.file_type().is_file() {
			if let Some(Parent) = Target.parent() {
				std::fs::create_dir_all(Parent)?;
			}

			std::fs::copy(Entry.path(), &Target)?;
		}
	}

	Ok(())
}

/// Put the previous tree back when a swap was interrupted between its two
/// renames.
///
/// A no-op when `Final` exists or `Previous` does not, so it is safe to call at
/// the start of every build.
pub fn Recover(Final:&str, Previous:&str) -> anyhow::Result<()> {
	if !std::path::Path::new(Final).exists()
		&& std::path::Path::new(Previous).exists()
	{
		std::fs::rename(Previous, Final)?;
	}

	Ok(())
}

/// Swap the staging tree into place, keeping the previous tree until the swap
/// wins.
///
/// Rename is the only atomic operation the filesystem offers, and a non-empty
/// directory cannot be replaced in one call: the previous tree moves aside, the
/// staging tree takes its place, and the previous tree is removed only after
/// that succeeds. A kill between the two renames is recovered at the start of
/// the next build (see `Recover`).
pub fn Swap(Final:&str, Staging:&str, Previous:&str) -> anyhow::Result<()> {
	if std::path::Path::new(Previous).exists() {
		std::fs::remove_dir_all(Previous)?;
	}

	let Had = std::path::Path::new(Final).exists();

	if Had {
		std::fs::rename(Final, Previous)?;
	}

	match std::fs::rename(Staging, Final) {
		Ok(()) => {
			if Had {
				std::fs::remove_dir_all(Previous)?;
			}

			Ok(())
		},

		Err(Why) => {
			if Had {
				let _ = std::fs::rename(Previous, Final);
			}

			Err(Why.into())
		},
	}
}

/// The files under `<tree>/vs` whose extension is `Extension`.
///
/// Three walks read this tree - the dependency scan, the CSS-import strip and
/// the stylesheet bundle - and each carried its own copy of the walk, the
/// error skip and the extension test. The extension test is the one that can
/// disagree: two of the three spelled `!= Some("js")` and the third
/// `== Some("css")`, which is the same predicate with the answer inverted, and
/// a fourth walk written from scratch would have had a fourth chance to get
/// it wrong.
fn Files(
	Out:&str,

	Extension:&'static str,
) -> impl Iterator<Item = walkdir::DirEntry> {
	walkdir::WalkDir::new(Join!(Out, "vs"))
		.into_iter()
		.filter_map(|Each| Each.ok())
		.filter(move |Each| {
			Each.file_type().is_file()
				&& crate::Classify::Extension::Fn(Each.path())
					== Some(Extension)
		})
}

/// The runtime packages the compiled tree actually references.
///
/// The set is derived, not maintained: it is the intersection of what the
/// dependency's own `package.json` declares and what the compiled modules
/// mention as a specifier. The hand-list this replaces (`DefaultPackages` in
/// `Plugin/Copy/Copy/Node/Modules.ts`) was eleven names kept in step by hand,
/// which is why the build failed the moment one of them was not installed.
fn Dependencies(
	Paths:&Layout::Struct,

	Out:&str,
) -> anyhow::Result<Vec<(String, String)>> {
	let Manifest = Read!(Join!(Paths.Dependency, "package.json"));

	let Parsed:serde_json::Value = serde_json::from_str(&Manifest)?;

	let Declared =
		R!(Parsed |> Key("dependencies") |> Objected).ok_or_else(|| {
			anyhow::anyhow!(
				"no `dependencies` in {}/package.json",
				Paths.Dependency
			)
		})?;

	let mut Referenced:BBTreeMap<String, String> = Default::default();

	for Entry in Files(Out, "js") {
		let Text = Read!(Entry.path());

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
				Referenced.insert(
					Name,
					R!(Version.as_str() |> Map(|Each| Each.to_string()) |> Default),
				);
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
		Some(Each) if Each.starts_with('@') => {
			match Parts.get(1) {
				Some(Second) => Some(format!("{}/{}", Each, Second)),

				None => None,
			}
		},

		Some(Each) if !Each.is_empty() => Some(Each.to_string()),

		_ => None,
	}
}

/// Copy every non-code file from the source tree into the output tree.
///
/// The compile writes `.ts` and nothing else, so without this the tree ships no
/// stylesheets, no `codicon.ttf`, no images and no `.html` - the workbench
/// loads and shows no icons, because the font its CSS points at does not exist.
/// This is the asset half of the build, and it belongs to the same mutation as
/// the compile that produces the half it complements.
fn Carry(From:&str, To:&str, Exclusions:&[&str]) -> anyhow::Result<usize> {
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

		// The compile's own exclusions, passed in rather than restated, so the
		// halves describe one set of inputs: a test fixture is not shipped just
		// because it is a `.png`. The three fragments used to be spelled again
		// here, which is how the two could drift.
		//
		// Code is skipped by language, not by the suffix the compiler currently
		// takes. `.tsx` and `.mts` are TypeScript the compiler does not compile
		// yet; testing `ends_with(".ts")` carried them as assets, which puts
		// source in a tree whose whole point is that it is the compiled half.
		if Exclusions.iter().any(|Each| !Each.is_empty() && Text.contains(Each))
			|| crate::Classify::SourceType::Fn(&Text).is_typescript()
		{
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
		.visit(&mut Prefixer { Prefix:Prefix.to_string() })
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

	fn visit_types(&self) -> VisitTypes { visit_types!(URLS) }

	fn visit_url(&mut self, URL:&mut CssUrl<'i>) -> Result<(), Self::Error> {
		let Text = URL.url.as_ref();

		let Absolute = Text.starts_with("data:")
			|| Text.starts_with("http")
			|| Text.starts_with('/');

		if !Absolute {
			URL.url =
				format!("{}{}", self.Prefix, Text.trim_start_matches("./"))
					.into();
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
fn Generated(Paths:&Layout::Struct) -> anyhow::Result<()> {
	let Out = Join!(Paths.Target, Paths.Out);

	let Messages = Join!(&Out, "nls.messages.js");

	Write!(
		&Messages,
		"// Generated by Rest::Server: the English message \
		 bundle.\nglobalThis._VSCODE_NLS_MESSAGES = [];\n",
	);

	let mut Sheets:Vec<std::path::PathBuf> = Files(&Out, "css")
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
		let Text = Read!(Each);

		let Directory = Each.parent().unwrap_or(std::path::Path::new("."));

		Bundle.push_str(&format!("\n/* {} */\n", Each.display()));

		Bundle.push_str(&Rewrite(&Text, &Prefix(&Home, Directory))?);
	}

	Write!(BundlePath(&Out), Bundle);

	println!(
		"generated	nls.messages.js	{} stylesheet(s) bundled",
		Sheets.len()
	);

	Ok(())
}
