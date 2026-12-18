//! # Server: compile the VS Code server tree, then place what it runs with
//!
//! ## What this is
//!
//! The `server` verb's orchestration: the ambient gates, the staging root,
//! the compile, and the ordered phases that carry, transform, generate, place
//! and manifest the tree. Each phase is its own module; this file owns only
//! the order and the gates.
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
//! - A phase inlined here: the tree swap, the walk, the dependency scan, the
//!   asset carry, the stylesheet bundle and the generated artefacts each have
//!   one owner in a child module.
//!
//! ## Schema index
//!
//! `Server` declares the operation and its phase children: `Staging`, `File`,
//! `Dependency`, `Carry`, `Stylesheet`, `Generated`, `Map`.

pub mod Carry;

pub mod Dependency;

pub mod File;

pub mod Generated;

pub mod Map;

pub mod Staging;

pub mod Stylesheet;

use crate::{Artifact, Compiler, Configuration, Extension, Layout};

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
	// neither.
	let SourceMaps = Flag!("SourceMaps");

	println!(
		"gates\tProduct={}\tClean={}\tDisable={}\tSourceMaps={}{}",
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

	let Final = Paths.Target;

	let StagingRoot = Layout::Default::Staging;

	let Previous = Layout::Default::Previous;

	// A swap interrupted between its two renames leaves the previous tree under
	// `Previous` and nothing at `Final`: put it back before starting.
	Staging::Recover(Final, Previous)?;

	// Every build starts from a clean staging root. When `Clean` is off the
	// previous tree is copied in first, so an additive build keeps what earlier
	// runs left - the same meaning the gate always had, without touching the
	// live tree.
	if std::path::Path::new(StagingRoot).exists() {
		std::fs::remove_dir_all(StagingRoot).map_err(|Cause| {
			anyhow::anyhow!("cannot clear staging tree {StagingRoot}: {Cause}")
		})?;
	}

	if !Clean && std::path::Path::new(Final).exists() {
		Staging::Copy_Tree(
			std::path::Path::new(Final),
			std::path::Path::new(StagingRoot),
		)?;
	}

	// All phases write to the staging root; nothing touches `Final` until the
	// swap.
	let Paths = Layout::Struct { Target:StagingRoot, ..Paths };

	let mut Options = Configuration::Compile::Struct::Fn(
		vec![vec![Join!(Paths.Dependency, Paths.Source)]],
		R!(Texted_List(Exclude)),
		Join!(Paths.Target, Paths.Out),
	);

	// The options the tree is compiled under: declared -> carried, one owner.
	let Profile = Configuration::Profile::Fn(Paths.Dependency, SourceMaps);

	println!("{}", Configuration::Profile::Line(&Profile));

	Options.Config = Profile.Config;

	Compiler::Run::Fn(Options, true).await?;

	let Out = Join!(Paths.Target, Paths.Out);

	let Source = Join!(Paths.Dependency, Paths.Source);

	let Packages = Dependency::Fn(&Paths, &Out)?;

	// Place the runtime packages the compiled tree references into the
	// `node_modules` beside `out/`: the node server resolves them from there,
	// and the tree only compiles, it does not install.
	let Module_Names:Vec<String> =
		Packages.iter().map(|(Name, _)| Name.clone()).collect();

	crate::Modules::Place(
		&Module_Names,
		&std::path::Path::new(Paths.Target).join("node_modules"),
		&[],
	)?;

	println!(
		"dependencies\t{} runtime package(s) referenced by the tree",
		Packages.len()
	);

	for (Name, Version) in &Packages {
		println!("\t{}@{}", Name, Version);
	}

	// Each phase is timed where it runs. These run one after another on one
	// thread, so the spans are additive - unlike the per-file compile, whose
	// sum counts every worker at once.
	let CarryStarted = std::time::Instant::now();

	let Assets = Carry::Fn(&Source, &Out, Exclude)?;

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
	// The fold rules the store froze for this build (`Platform`/`Define`
	// rows), scoped to the active variant; a store with no rows leaves the
	// tree vanilla.
	let Variant = crate::Define::Variant();

	let Defines = match crate::Define::Rules(
		std::path::Path::new(&crate::CLI::Dispatch::Store::Path()),

		Variant.as_deref(),
	) {
		Ok(Each) => Each,

		Err(Cause) => {
			println!("refused	freeze rules: {Cause}");

			Vec::new()
		},
	};

	println!("freezes	{} fold rule(s)", Defines.len());

	let Realised = crate::Apply::Configured(
		std::path::Path::new(&Out),
		&crate::Apply::Policy {
			Defines:&Defines,
			..crate::Apply::Policy::Empty()
		},
	);

	let Stripped = Realised.Written.len();

	for Each in &Realised.Refused {
		println!("refused	{}: {}", Each.Module, Each.Reason);
	}

	// A map describes the text the compile produced; the transform pass
	// rewrote some of those modules, so their maps and map comments go.
	let Dropped = Map::Fn(&Realised.Written)?;

	let StripSpan = StripStarted.elapsed();

	let GenerateStarted = std::time::Instant::now();

	Generated::Fn(&Paths)?;

	let GenerateSpan = GenerateStarted.elapsed();

	println!(
		"carried	{} asset(s) · stripped {} module(s) · {} map(s) dropped · \
		 bundle written",
		Assets, Stripped, Dropped
	);

	let PlaceStarted = std::time::Instant::now();

	Artifact::Server::Fn(&Paths)?;

	// The runtime packages the placed extensions import. A per-file compiled
	// extension keeps its bare imports; the directory they resolve against is
	// `extensions/node_modules`.
	Extension::Packages::Fn(&Paths)?;

	let PlaceSpan = PlaceStarted.elapsed();

	// After the placements: the manifest describes the extensions that are
	// now in the tree, so it is derived from the tree this run produced.
	let ManifestStarted = std::time::Instant::now();

	Extension::Fn(&Paths)?;

	let ManifestSpan = ManifestStarted.elapsed();

	// Then their entry points: 8 of 21 are per-file `out/` targets this
	// compiler produces; the 13 bundled ones are counted, not guessed at.
	let ExtensionStarted = std::time::Instant::now();

	let ExtensionOutcome = Extension::Compile(&Paths).await;

	let ExtensionSpan = ExtensionStarted.elapsed();

	println!(
		"phases\tcarry {:?} · strip {:?} · generate {:?} · place {:?} · \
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
	Staging::Swap(Final, StagingRoot, Previous)?;

	// Record who produced the tree's placed artefacts, at which profile and
	// under which freeze lock: a ready `.app` can then answer which code made
	// each dependency. A store that is absent is left absent.
	let Store = std::path::Path::new("../../Target/Knowledge.redb");

	if Store.is_file() {
		let Variant = std::env::var("ProductFlavor").unwrap_or_default();

		let Lock = Store::ProducedBy::Lock_Digest(Store, &Variant);

		let Profile = match cfg!(debug_assertions) {
			true => "debug",

			false => "release",
		};

		match std::env::current_exe() {
			Ok(Binary) => {
				for Artifact in [
					"Element/Rest/Target/Microsoft/VSCode/out/vs",
					"Element/Rest/Target/Microsoft/VSCode/extensions",
					"Element/Rest/Target/Microsoft/VSCode/node_modules.asar",
				] {
					match Store::ProducedBy::Record(
						Store,
						Artifact,
						"Rest server",
						Profile,
						&Binary,
						&Lock,
					) {
						Ok(_) => {},

						Err(Cause) => {
							println!("producer	refused	{Artifact}: {Cause}");
						},
					}
				}
			},

			Err(Cause) => {
				println!("producer	refused	nothing recorded: {Cause}");
			},
		}
	}

	Ok(())
}
