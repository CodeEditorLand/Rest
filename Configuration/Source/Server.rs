//! # Server: compile the VS Code server tree, then place what it runs with
//!
//! ## Contract
//!
//! - `Product() -> crate::Flavor::Enum`: reads the `Product` environment gate
//!   and parses it as a `Flavor`.
//! - `Fn() -> anyhow::Result<()>`: recovers/clears staging, compiles the
//!   dependency `src` tree into `out/`, then runs carry, transform, generate,
//!   place, manifest and extension phases in order and swaps the staged tree
//!   into the final target.
//! - `MUST` refuse a failed compile before any placement (mechanism: `?` on
//!   `Compiler::Run::Fn`).
//! - `MUST` write every phase to the staging root and touch the final target
//!   only at the swap (mechanism: `Layout::Struct { Target: StagingRoot, .. }`
//!   and `Staging::Swap`).
//! - Refuses an I/O or phase error as `Err` (mechanism: `anyhow::Result`).
//! - The file-level passes write their one-file modules into the staged tree:
//!   `Rewrite::Payload::Files` (stylesheet payloads and the webview shell),
//!   `Expose::Files` (`vs/workbench/browser/CELExposeAccessor.js`, the module
//!   `Expose::Fn` imports), and the `Substitute::Install` (the telemetry,
//!   update and extension-gallery providers), the
//!   `Builtin`/`Search`/`Telemetry`/`ExtHostShim`/`Asset` passes; each is
//!   marker- or content-guarded and skipped by `Disable`.
//! - `MUST` omit the `vsda` package from the placed runtime dependencies and
//!   print `vsda\tomitted` naming the consequence (mechanism: the package
//!   filter and the `Vsda_Omitted` note). `vsda` is VS Code's signing module;
//!   the workspace copy is a stub with no `validator`/`signer` exports, and
//!   the server calls `new vsda.validator()` on every WebSocket upgrade when
//!   the directory exists, which throws and drops the connection. With the
//!   directory absent the server sets `_vsdaMod = null` and accepts the
//!   unsigned handshake.
//!
//! ## Limits
//!
//! - Reads the `Product`, `ProductFlavor`, `Clean`, `Disable` and `SourceMaps`
//!   environment flags; a caller cannot supply the layout as a value yet.
//! - Producer records are written only when `../../Target/Knowledge.redb`
//!   exists; a failed record prints and does not fail the build.
//! - Does not roll back a failed phase; the final target is untouched until
//!   `Staging::Swap`.
//! - Does not sign the WebSocket handshake: no real `vsda` signing module is
//!   available in this workspace, so the served tree deliberately performs the
//!   unsigned handshake. Replacing the workspace stub with a real `vsda`
//!   package and relaxing this omission filter to place it is the path to a
//!   signed handshake; `Rest` cannot verify or mint signatures itself.
//!
//! Implementation detail: `Exclude` is the compile exclusion list used only by
//! `Fn`.
//!
//! Cohesive mechanism: `Fn` owns the ordered phase sequence and the `Product`
//! gate shared with `Product`.
//!
//! Because: the layout, gates and phase order are one mutation's facts, not
//! values spread across a shell script, JSON config and CLI flags.

pub mod Carry;

pub mod Dependency;

pub mod File;

pub mod Generated;

pub mod Map;

pub mod Polyfill;

pub mod Product;

pub mod Staging;

pub mod Stylesheet;

use crate::{Artifact, Compiler, Configuration, Extension, Layout};

/// The module sides a product's tree serves: a `Static`/`IPC` tree serves the
/// web and desktop workbenches and the node extension host (the Sidecar/Cocoon
/// lane: `@vscode/ripgrep-universal`, `node-pty`, `@vscode/spdlog`, ...), an
/// `ExtensionHost` tree only the extension host, a `Server` tree every side.
fn Needed_Sides(Product:&str) -> &'static [&'static str] {
	match Product {
		"Static" | "IPC" => &["Node", "Webview", "Desktop", "Shared", "Worker"],

		"ExtensionHost" | "ExtensionHostWorker" => &["Node", "Shared"],

		"Desktop" => &["Webview", "Desktop", "Shared"],

		_ => &["Node", "Webview", "Desktop", "Worker", "Shared"],
	}
}

/// Named lean deltas: optional packages a variant may drop by feature name
/// (`Lean=LocalTranscription,Playwright`). Nothing is dropped unless the
/// variant asks for it by name.
const Lean:&[(&str, &[&str])] = &[
	("LocalTranscription", &["foundry-local-sdk"]),
	("Playwright", &["playwright-core"]),
];

/// The capability this build realises, read from the `Product` gate.
///
/// The set and its refusal live in `Flavor`; callers compare the enum rather
/// than a spelling.
pub fn Product() -> crate::Flavor::Enum {
	crate::Flavor::Enum::Parse(&R!(std::env::var("Product") |> Default))
}

/// The fragments the compile skips.
///
/// `/test/` rather than `test`: the matcher is a substring of the full path,
/// so a bare `test` would also swallow `latest/`. The test corpus does not
/// belong in a served product.
const Exclude:&[&str] = &["node_modules", ".d.ts", "/test/"];

/// Compile the server, then realise the tree it runs with.
///
/// # Errors
///
/// Returns an error when staging recovery, the compile, a phase, the tree swap
/// or the extension compile fails.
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

	// The UI/rendering gate: skips only the CSS/compositor/eager payloads; the
	// wire payloads (polyfills, telemetry off, polling, lifecycle) still run.
	let DisableUIFixes = Flag!("DisableUIFixes");

	// The one switch for source maps in the tree Rest hands on: on writes a
	// `.map` beside each module and the comment that points at it; off writes
	// neither.
	let SourceMaps = Flag!("SourceMaps");

	// Output-shape gates: `Minify` trims whitespace in the emitted JS;
	// `StripComments` drops the preserved comments (the pinned tsconfig keeps
	// them by default, `removeComments: false`).
	let Minify = Flag!("Minify");

	let StripComments = Flag!("StripComments");

	// Rename `#private` class members to short names after codegen.
	let Mangle = Flag!("Mangle");

	println!(
		"gates	Product={}	Clean={}	Disable={}	DisableUIFixes={}	SourceMaps={}	Minify={}	StripComments={}	Mangle={}{}",
		Product().As_str(),
		Clean,
		Disable,
		DisableUIFixes,
		SourceMaps,
		Minify,
		StripComments,
		Mangle,
		match Disable {
			true =>
				" (ambient: payloads and downstream transforms skipped - vanilla tree)",

			false => " (ambient: Rest acts on this in Rewrite::Payload)",
		},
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
	let Profile = Configuration::Profile::Fn(
		Paths.Dependency,
		SourceMaps,
		Minify,
		StripComments,
		Mangle,
	);

	println!("{}", Configuration::Profile::Line(&Profile));

	Options.Config = Profile.Config;

	Compiler::Run::Fn(Options, true).await?;

	let Out = Join!(Paths.Target, Paths.Out);

	let Source = Join!(Paths.Dependency, Paths.Source);

	// Emit the type declarations of the compiled modules consumers import
	// through the pnpm link (`@codeeditorland/rest/Target/.../uri.js`
	// resolves `uri.d.ts` beside it); derived from the pinned source with
	// `tsrs`.
	let Declared = crate::Declare::Fn(
		std::path::Path::new(&Out),
		std::path::Path::new(&Source),
	)
	.map_err(|Each| anyhow::anyhow!(Each))?;

	println!("declare	{} declaration file(s) emitted", Declared);

	let Packages = Dependency::Fn(&Paths, &Out)?;

	// `vsda` is VS Code's signing module. The workspace copy is a stub
	// (`console.log('hello')`, no `validator`/`signer` exports); the server
	// loads `<tree>/node_modules/vsda` whenever the directory exists and
	// calls `new vsda.validator()` on every WebSocket upgrade, which throws
	// and drops the connection. With the directory absent the server skips
	// signing (`_vsdaMod = null`) and accepts the unsigned handshake.
	//
	// The package set is filtered by the sides the product's tree serves and
	// by the named `Lean` deltas (`Lean=LocalTranscription,...`); everything
	// else the compiled tree references is placed - full by default.
	let Product_Name = Product().As_str();

	let Needed = Needed_Sides(Product_Name);

	let Lean_Requested:Vec<String> = std::env::var("Lean")
		.unwrap_or_default()
		.split(',')
		.map(|Each| Each.trim().to_string())
		.filter(|Each| !Each.is_empty())
		.collect();

	let mut Lean_Dropped:Vec<String> = Vec::new();

	for (Feature, Names) in Lean {
		if Lean_Requested.iter().any(|Each| Each == Feature) {
			for Name in *Names {
				Lean_Dropped.push(Name.to_string());
			}
		}
	}

	let mut Omitted:Vec<String> = Vec::new();

	let mut Vsda_Omitted = false;

	let Packages:Vec<Dependency::Package> = Packages
		.into_iter()
		.filter(|Each| {
			if Each.Name == "vsda" {
				Vsda_Omitted = true;

				return false;
			}

			let Keep = Each
				.Sides
				.iter()
				.any(|Side| Needed.contains(&Side.as_str()))
				&& (!Lean_Dropped.contains(&Each.Name));

			if !Keep {
				Omitted.push(Each.Name.clone());
			}

			Keep
		})
		.collect();

	if !Omitted.is_empty() {
		println!(
			"filter	dropped {} package(s) (product={Product_Name}): {}",
			Omitted.len(),
			Omitted.join(", ")
		);
	}

	if Vsda_Omitted {
		println!(
			"vsda\tomitted\tworkspace vsda is a stub (no validator/signer \
			 exports); the server skips signing and accepts the unsigned \
			 WebSocket handshake"
		);
	}

	// Place the runtime packages the compiled tree references into the
	// `node_modules` beside `out/`: the node server resolves them from there,
	// and the tree only compiles, it does not install.

	crate::Modules::Place(
		&{
			let Eliminated:Vec<String> =
				Packages.iter().map(|Each| Each.Name.clone()).collect();

			Eliminated
		},
		&std::path::Path::new(Paths.Target).join("node_modules"),
		&[],
	)?;

	println!(
		"dependencies	{} runtime package(s) referenced by the tree",
		Packages.len()
	);

	for Each in &Packages {
		println!(
			"	{}@{}	[{}]",
			Each.Name,
			Each.Version,
			Each.Sides.iter().cloned().collect::<Vec<_>>().join(",")
		);
	}

	// Each phase is timed where it runs. These run one after another on one
	// thread, so the spans are additive - unlike the per-file compile, whose
	// sum counts every worker at once.
	let CarryStarted = std::time::Instant::now();

	let Assets = Carry::Fn(&Source, &Out, Exclude)?;

	let CarrySpan = CarryStarted.elapsed();

	let StripStarted = std::time::Instant::now();

	// The transform family runs here live: the CSS import strip the workbench
	// needs to mount (a browser refuses a CSS import as a module script), the
	// node_modules replacement, the static-block and worker-URL rewrites, the
	// icons and output-folder rewrites, and the dangling source-map comment
	// guard. A refused module is left as compiled and reported by name.
	//
	// The shell polyfill bundles are derived here, at tree-build time, from
	// the current `Rewrite/Polyfill/*.ts` and `Wind/Target/IPC`; the Rest
	// binary no longer embeds them, so `cargo build -p Rest` is independent of
	// Wind's Target. The payload directory the transform reads is the tree's
	// own `rewrite/` dir (the live watch overrides it with its dev dir).
	let Polyfills =
		crate::Server::Polyfill::Fn(std::path::Path::new(Paths.Target))
			.map_err(|Each| anyhow::anyhow!(Each))?;

	println!("polyfills	{Polyfills} bundle(s) written");

	// SAFETY: one-shot tree build; the transform below reads the variable.
	unsafe {
		std::env::set_var(
			"RestPayloadDir",
			crate::Server::Polyfill::Dir(std::path::Path::new(Paths.Target)),
		);
	}

	// The fold rules the store froze for this build (`Platform`/`Define`/
	// `Product`/`Folder` rows), scoped to the active variant; a store with no
	// rows leaves the tree vanilla.
	let Product = crate::Server::Product::Fn(
		std::path::Path::new(&Out),
		Disable,
		DisableUIFixes,
	);

	println!("freezes	{} fold rule(s)", Product.Defines.len());

	println!(
		"drag	{} drag + {} no-drag selector(s)",
		Product.Drag.Drag.len(),
		Product.Drag.NoDrag.len()
	);

	// `Product` resolves the store's `Substitute` rows, or the contracts Rest
	// ships a provider for when the store carries none; its whole-tree `Apply`
	// pass is restricted to `telemetryService` by default because the update
	// contracts are registration surfaces and the gallery provider is installed
	// beside a copied upstream module. Place the providers Rest actually ships
	// (telemetry, both workbench update variants and the extension gallery)
	// and replace their upstream modules here; the rest of the registry has no
	// Rest provider and is left alone. An explicit `Substitute` row lifts the
	// default restriction (see `Server::Product`).
	let Substitutes =
		crate::Substitute::Install::Fn(std::path::Path::new(&Out), Disable);

	for Each in &Substitutes.Refused {
		println!("refused	substitute: {}", Each);
	}

	println!(
		"substitute	{} provider/re-export module(s) written \\ {} already \
		 present \\ {} refused",
		Substitutes.Written.len(),
		Substitutes.Unchanged,
		Substitutes.Refused.len()
	);

	let Realised =
		crate::Apply::Configured(std::path::Path::new(&Out), &Product.Policy());

	for Each in &Realised.Refused {
		println!("refused	{}: {}", Each.Module, Each.Reason);
	}

	// The stylesheet payloads are not modules the module pass walks: append
	// the owned sheets (editor/terminal GPU layers) once, marker guarded.
	let Sheets = crate::Rewrite::Payload::Files(
		std::path::Path::new(&Out),
		Disable,
		DisableUIFixes,
	);

	for Each in &Sheets.Refused {
		println!("payloads	refused {}: {}", Each.Path.display(), Each.Reason);
	}

	println!(
		"payloads	{} stylesheet(s) written \\ {} already present \\ {} refused",
		Sheets.Written.len(),
		Sheets.Unchanged,
		Sheets.Refused.len()
	);

	// The workbench services accessor the three workbench-creating modules
	// import: write the compiled module into the tree once.
	let Accessor = crate::Expose::Files(std::path::Path::new(&Out), Disable);

	println!(
		"expose	{} accessor module(s) written \\ {} already present",
		Accessor.Written.len(),
		Accessor.Unchanged
	);

	// In a built workbench `environmentService.isBuilt` yields no bundled
	// extensions (the dev DOM path is empty); rewrite the scanner to read the
	// shipped `extensions.manifest.json` instead, once, marker guarded.
	let Builtins =
		crate::Rewrite::Builtin::Files(std::path::Path::new(&Out), Disable);

	println!(
		"builtin	{} scanner(s) rewritten \\ {} already present",
		Builtins.Written.len(),
		Builtins.Unchanged
	);

	// This route has no extension host, so nothing registers a search
	// provider; rewrite the desktop search service to register a
	// Mountain-backed provider (search:findFiles / search:findInFiles).
	let Searches =
		crate::Rewrite::Search::Files(std::path::Path::new(&Out), Disable);

	println!(
		"search	{} provider module(s) rewritten \\ {} already present",
		Searches.Written.len(),
		Searches.Unchanged
	);

	// The 1DS telemetry endpoints in the compiled tree point at Microsoft;
	// rewrite them to an unreachable host (the stale NetworkProxy blocklist
	// matched nothing).
	let Telemetry =
		crate::Rewrite::Telemetry::Files(std::path::Path::new(&Out), Disable);

	println!(
		"telemetry	{} endpoint module(s) rewritten \\ {} already present",
		Telemetry.Written.len(),
		Telemetry.Unchanged
	);

	// The Wind extension-host shim fakes the handshake and cannot answer
	// `$participateInSave`; skip the ext-host save participant when the shim
	// is active so saves do not burn the 1750 ms upstream timeout.
	let ExtHostShim =
		crate::Rewrite::ExtHostShim::Files(std::path::Path::new(&Out), Disable);

	println!(
		"exthost-shim	{} save-participant module(s) rewritten \\ {} already present",
		ExtHostShim.Written.len(),
		ExtHostShim.Unchanged
	);

	// Extension assets (the Seti icon font, extension icons and styles) must
	// load from the https dev origin on an https page; WebKit blocks
	// `vscode-file://` subresources as mixed content.
	let Asset =
		crate::Rewrite::Asset::Files(std::path::Path::new(&Out), Disable);

	println!(
		"asset	{} network module(s) rewritten \\ {} already present",
		Asset.Written.len(),
		Asset.Unchanged
	);

	// A map describes the text the compile produced; the transform pass
	// rewrote some of those modules, so their maps and map comments go.
	let mut Rewritten = Realised.Written.clone();

	Rewritten.extend(Substitutes.Written.iter().cloned());

	Rewritten.extend(Builtins.Written.iter().cloned());

	Rewritten.extend(Searches.Written.iter().cloned());

	Rewritten.extend(Telemetry.Written.iter().cloned());

	Rewritten.extend(Asset.Written.iter().cloned());

	Rewritten.extend(ExtHostShim.Written.iter().cloned());

	let Dropped = Map::Fn(&Rewritten)?;

	let StripSpan = StripStarted.elapsed();

	let GenerateStarted = std::time::Instant::now();

	Generated::Fn(&Paths)?;

	let GenerateSpan = GenerateStarted.elapsed();

	println!(
		"carried	{} asset(s) \\ stripped {} module(s) \\ {} map(s) dropped \\ \
		 bundle written",
		Assets,
		Realised.Written.len(),
		Dropped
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

	// Then their entry points: per-file `out/` targets this compiler produces;
	// the bundled ones are counted, not guessed at.

	println!(
		"phases\tcarry {:?} \\ strip {:?} \\ generate {:?} \\ place {:?} \\ \
		 manifest {:?} \\ extensions {:?}",
		CarrySpan,
		StripSpan,
		GenerateSpan,
		PlaceSpan,
		ManifestStarted.elapsed(),
		std::time::Instant::now().elapsed()
	);

	Extension::Compile(&Paths).await?;

	// Only now, with every phase green, does the new tree replace the old one.
	Staging::Swap(Final, StagingRoot, Previous)?;

	// Record who produced the tree's placed artefacts, at which profile and
	// under which freeze lock: a ready `.app` can then answer which code made
	// each dependency. A store that is absent is left absent.
	let Store = std::path::Path::new("../../Target/Knowledge.redb");

	if crate::Model::Fact::Legacy() && Store.is_file() {
		let Variant = R!(std::env::var("ProductFlavor") |> Default);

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
