//! # Server::Run::Fn: compile the server, then realise the tree it runs with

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

	// Opt-in upstream VS Code test staging (`LandTestMode=1|on|true|yes`).
	// Read once here: the gate printed below and the stage at the end of this
	// function must act on the same value. With the gate off nothing is added
	// to the tree and the default product build is unchanged. The whole test
	// stage exists only when Rest is compiled with the off-by-default
	// `TestStage` Cargo feature, so a normal Rest binary can never stage
	// tests or test-only dependencies whatever the ambient environment says.
	#[cfg(feature = "TestStage")]
	let TestMode = crate::Test::Gate::Enabled::Fn();

	// A test build needs a Rest binary compiled with the opt-in `TestStage`
	// feature. Refuse loudly instead of silently producing a product tree when
	// `LandTestMode` asks for staging the binary cannot perform.
	#[cfg(not(feature = "TestStage"))]
	if matches!(
		Hosted::Environment::Read::String("LandTestMode")
			.unwrap_or_default()
			.trim()
			.to_ascii_lowercase()
			.as_str(),
		"1" | "on" | "true" | "yes"
	) {
		return Err(anyhow::anyhow!(
			"LandTestMode is set but this Rest binary was built without the \
			 TestStage feature; rebuild Rest with `cargo build -p Rest \
			 --features TestStage` for a test build"
		));
	}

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

			false =>
				" (ambient: Rest acts on this in Rewrite::Shapes::Payload)",
		},
	);

	let Paths = Layout::Default::Fn::Fn();

	let Final = Paths.Target;

	let StagingRoot = Layout::Default::Staging::Const;

	let Previous = Layout::Default::Previous::Const;

	// A swap interrupted between its two renames leaves the previous tree under
	// `Previous` and nothing at `Final`: put it back before starting.
	Staging::Recover::Fn(Final, Previous)?;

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
		Staging::Copy_Tree::Fn(
			std::path::Path::new(Final),
			std::path::Path::new(StagingRoot),
		)?;
	}

	// An additive build seeds the staging root from the previous tree. When
	// that tree was test-staged, its harness, compiled test modules, fixture
	// overlay and test-only packages must never be carried into the next
	// build: purge them before any product phase, whether this is a product
	// build or a test build that will restage only its own selection.
	Purge_Test_Artifacts(StagingRoot)?;

	// All phases write to the staging root; nothing touches `Final` until the
	// swap.
	let Paths = Layout::RestLayoutRow { Target: StagingRoot, ..Paths };

	let mut Options = Configuration::Request::Compile::RequestCompileRow::Fn(
		vec![vec![Join!(Paths.Dependency, Paths.Source)]],
		R!(Texted_List(Exclude)),
		Join!(Paths.Target, Paths.Out),
	);

	// The options the tree is compiled under: declared -> carried, one owner.
	let Profile = Configuration::Request::Profile::Fn::Fn(
		Paths.Dependency,
		SourceMaps,
		Minify,
		StripComments,
		Mangle,
	);

	println!("{}", Configuration::Request::Profile::Line::Fn(&Profile));

	// Cloned: the test stage at the end of this function compiles the selected
	// upstream test roots with the same options when `TestMode` is on.
	Options.Config = Profile.Config.clone();

	Compiler::Lifecycle::Run::Fn::Fn(Options, true).await?;

	let Out = Join!(Paths.Target, Paths.Out);

	let Source = Join!(Paths.Dependency, Paths.Source);

	// Emit the type declarations of the compiled modules consumers import
	// through the pnpm link (`@codeeditorland/rest/Target/.../uri.js`
	// resolves `uri.d.ts` beside it); derived from the pinned source with
	// `tsrs`.
	let Declared = crate::Declare::Fn::Fn(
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

	let Lean_Requested: Vec<String> = Hosted::Environment::Read::String("Lean")
		.unwrap_or_default()
		.split(',')
		.map(|Each| Each.trim().to_string())
		.filter(|Each| !Each.is_empty())
		.collect();

	let mut Lean_Dropped: Vec<String> = Vec::new();

	for (Feature, Names) in Lean {
		if Lean_Requested.iter().any(|Each| Each == Feature) {
			for Name in *Names {
				Lean_Dropped.push(Name.to_string());
			}
		}
	}

	let mut Omitted: Vec<String> = Vec::new();

	let mut Vsda_Omitted = false;

	let Packages: Vec<Dependency::Package::Struct::Struct> = Packages
		.into_iter()
		.filter(|Each| {
			if Each.Name == "vsda" {
				Vsda_Omitted = true;

				return false;
			}

			let Keep =
				Each.Sides.iter().any(|Side| Needed.contains(&Side.as_str()))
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

	crate::Modules::Place::Fn(
		&{
			let Eliminated: Vec<crate::Modules::Place::Requirement> = Packages
				.iter()
				.map(|Each| {
					crate::Modules::Place::Requirement {
						Name: Each.Name.clone(),

						Range: match Each.Version.is_empty() {
							true => String::from("*"),

							false => Each.Version.clone(),
						},

						Scope: None,
					}
				})
				.collect();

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
	let Clock = Hosted::Time::System_Clock::System_Clock::New();

	let CarryStarted = Clock.Uptime();

	let Assets = Carry::Fn(&Source, &Out, Exclude)?;

	let CarrySpan = Clock.Uptime().saturating_sub(CarryStarted);

	let StripStarted = Clock.Uptime();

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
			crate::Server::Polyfill::Dir::Fn(std::path::Path::new(
				Paths.Target,
			)),
		);
	}

	// The fold rules the store froze for this build (`Platform`/`Define`/
	// `Product`/`Folder` rows), scoped to the active variant; a store with no
	// rows leaves the tree vanilla.
	let Product = crate::Server::Product::Fn::Fn(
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

	let Realised = crate::Apply::Configured::Fn(
		std::path::Path::new(&Out),
		&Product.Policy(),
	);

	for Each in &Realised.Refused {
		println!("refused	{}: {}", Each.Module, Each.Reason);
	}

	// The stylesheet payloads are not modules the module pass walks: append
	// the owned sheets (editor/terminal GPU layers) once, marker guarded.
	let Sheets = crate::Rewrite::Shapes::Payload::Apply::Files::Fn(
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
	let Accessor =
		crate::Expose::Accessor::Files::Fn(std::path::Path::new(&Out), Disable);

	println!(
		"expose	{} accessor module(s) written \\ {} already present",
		Accessor.Written.len(),
		Accessor.Unchanged
	);

	// In a built workbench `environmentService.isBuilt` yields no bundled
	// extensions (the dev DOM path is empty); rewrite the scanner to read the
	// shipped `extensions.manifest.json` instead, once, marker guarded.
	let Builtins = crate::Rewrite::Pass::Builtin::Result::Files::Fn(
		std::path::Path::new(&Out),
		Disable,
	);

	println!(
		"builtin	{} scanner(s) rewritten \\ {} already present",
		Builtins.Written.len(),
		Builtins.Unchanged
	);

	// Upstream's Node server serves `/static/*` relative to the tree root; the
	// workbench's rewritten worker/iframe URLs and the builtin scanner's
	// manifest live at the origin-root `/Static/*` layout the bundled shell
	// serves. Route those paths through the same tree resolver here so the
	// Rest Node server answers them instead of returning 404.
	let Static_Aliases = crate::Rewrite::Pass::Static::Files::Fn(
		std::path::Path::new(&Out),
		Disable,
	);

	println!(
		"static	{} server module(s) rewritten \\ {} already present",
		Static_Aliases.Written.len(),
		Static_Aliases.Unchanged
	);

	// Built-in extensions load shared packages hoisted outside their extension
	// roots. Bind require('vscode') from those packages to the loading
	// extension, and evict the package before the next extension loads, so
	// output channels and notifications keep the correct extension identity.
	// The canonical fix is in the pinned Editor sources; this pass covers
	// clean or older compiled Editor output and accepts canonical output as-is.
	let ExtHostAPIBinding = crate::Rewrite::Pass::ExtHostAPIBinding::Files::Fn(
		std::path::Path::new(&Out),
		Disable,
	);

	for Each in &ExtHostAPIBinding.Refused {
		println!("refused\textHost API binding: {Each}");
	}

	println!(
		"ext-host-api-binding	{} module(s) rewritten \\ {} already present \\ \
		 {} refused",
		ExtHostAPIBinding.Written.len(),
		ExtHostAPIBinding.Unchanged,
		ExtHostAPIBinding.Refused.len()
	);

	if !ExtHostAPIBinding.Refused.is_empty() {
		return Err(anyhow::anyhow!(
			"extHost API binding rewrite refused: {}",
			ExtHostAPIBinding.Refused.join("; ")
		));
	}

	// This route has no extension host, so nothing registers a search
	// provider; rewrite the desktop search service to register a
	// Mountain-backed provider (search:findFiles / search:findInFiles).
	let Searches = crate::Rewrite::Pass::Search::Files::Fn(
		std::path::Path::new(&Out),
		Disable,
	);

	println!(
		"search	{} provider module(s) rewritten \\ {} already present",
		Searches.Written.len(),
		Searches.Unchanged
	);

	// The web workbench has no Electron main process, so its browser route
	// only registers the File System Access provider; rewrite it to register a
	// Mountain-backed `file` provider over the renderer IPC loopback so a
	// host-path workspace resolves real files.
	let Filesystem = crate::Rewrite::Pass::Filesystem::Fn(
		std::path::Path::new(&Out),
		Disable,
	);

	println!(
		"filesystem	{} provider module(s) rewritten \\ {} already present",
		Filesystem.Written.len(),
		Filesystem.Unchanged
	);

	// The 1DS telemetry endpoints in the compiled tree point at Microsoft;
	// rewrite them to an unreachable host (the stale NetworkProxy blocklist
	// matched nothing).
	let Telemetry = crate::Rewrite::Pass::Telemetry::Files::Fn(
		std::path::Path::new(&Out),
		Disable,
	);

	println!(
		"telemetry	{} endpoint module(s) rewritten \\ {} already present",
		Telemetry.Written.len(),
		Telemetry.Unchanged
	);

	// Extension assets (the Seti icon font, extension icons and styles) must
	// load from the https dev origin on an https page; WebKit blocks
	// `vscode-file://` subresources as mixed content.
	let Asset = crate::Rewrite::Pass::Asset::Files::Fn(
		std::path::Path::new(&Out),
		Disable,
	);

	println!(
		"asset	{} network module(s) rewritten \\ {} already present",
		Asset.Written.len(),
		Asset.Unchanged
	);

	// The workbench product icon (titlebar `.window-appicon`, welcome sheets
	// and the bundled CSS URLs) is the variant icon Maintain prepared from the
	// same source as the Tauri set; overlay it after the tree compile so a
	// rebuild outside Maintain keeps the Land icon instead of upstream's.
	let Icon = crate::Rewrite::Pass::Icon::Files::Fn(
		std::path::Path::new(&Out),
		Disable,
	);

	println!(
		"icon	{} workbench icon(s) overlaid \\ {} already current",
		Icon.Written.len(),
		Icon.Unchanged
	);

	let Refused: Vec<String> = [
		&Builtins.Refused,
		&Static_Aliases.Refused,
		&Searches.Refused,
		&Filesystem.Refused,
		&Telemetry.Refused,
		&Asset.Refused,
		&Icon.Refused,
		&Accessor.Refused,
	]
	.into_iter()
	.flat_map(|Each| Each.iter().cloned())
	.collect();

	for Each in &Refused {
		println!("refused\trewrite: {Each}");
	}

	if !Refused.is_empty() {
		return Err(anyhow::anyhow!(
			"tree rewrite refused: {}",
			Refused.join("; ")
		));
	}

	// A map describes the text the compile produced; the transform pass
	// rewrote some of those modules, so their maps and map comments go.
	let mut Rewritten = Realised.Written.clone();

	Rewritten.extend(Substitutes.Written.iter().cloned());

	Rewritten.extend(Builtins.Written.iter().cloned());

	Rewritten.extend(Static_Aliases.Written.iter().cloned());

	Rewritten.extend(ExtHostAPIBinding.Written.iter().cloned());

	Rewritten.extend(Searches.Written.iter().cloned());

	Rewritten.extend(Filesystem.Written.iter().cloned());

	Rewritten.extend(Telemetry.Written.iter().cloned());

	Rewritten.extend(Asset.Written.iter().cloned());

	let Dropped = Map::Fn(&Rewritten)?;

	let StripSpan = Clock.Uptime().saturating_sub(StripStarted);

	let GenerateStarted = Clock.Uptime();

	Generated::Fn(&Paths)?;

	// Upstream's gulp build emits the browser credential crypto bundle from
	// `build/next/agentHostCryptoEntry.ts`; TypeScript compilation cannot
	// produce it. Generate it after placement so Rolldown resolves
	// `libsodium-wrappers` and `@hpke/core` from the tree's own
	// `node_modules`, and keep it out of `Generated::Fn` so that phase stays
	// usable on a minimal NLS fixture.
	crate::Server::Generated::Agent_Host_Crypto::Fn(&Paths)?;

	let GenerateSpan = Clock.Uptime().saturating_sub(GenerateStarted);

	println!(
		"carried	{} asset(s) \\ stripped {} module(s) \\ {} map(s) dropped \\ \
		 bundle written",
		Assets,
		Realised.Written.len(),
		Dropped
	);

	let PlaceStarted = Clock.Uptime();

	Artifact::Server::Fn::Fn(&Paths)?;

	// The marketplace built-ins `product.json` pins (`ms-vscode.js-debug`,
	// its companion and the JS profile table) are not directories in the
	// upstream source tree. Stage them into the same extensions root from a
	// verified cache archive or the configured gallery, before the manifest
	// scan below, so the manifest records them as built-ins. Soft-skip is the
	// default when offline; `LandBuiltinExtensionMode=require` makes a
	// missing or unverified pin fail the build.
	Extension::Builtin::Fn::Fn(&Paths).await?;

	// The runtime packages the placed extensions import. A per-file compiled
	// extension keeps its bare imports; the directory they resolve against is
	// `extensions/node_modules`.
	Extension::Packages::Fn(&Paths)?;

	let PlaceSpan = Clock.Uptime().saturating_sub(PlaceStarted);

	// After the placements: the manifest describes the extensions that are
	// now in the tree, so it is derived from the tree this run produced.
	let ManifestStarted = Clock.Uptime();

	Extension::Manifest::Fn::Fn(&Paths)?;

	// Then their entry points: per-file `out/` targets this compiler produces;
	// the bundled ones are counted, not guessed at.

	let ManifestSpan = Clock.Uptime().saturating_sub(ManifestStarted);

	let ExtensionsStarted = Clock.Uptime();

	println!(
		"phases\tcarry {:?} \\ strip {:?} \\ generate {:?} \\ place {:?} \\ \
		 manifest {:?} \\ extensions {:?}",
		CarrySpan,
		StripSpan,
		GenerateSpan,
		PlaceSpan,
		ManifestSpan,
		Clock.Uptime().saturating_sub(ExtensionsStarted)
	);

	Extension::Compile::Fn(&Paths).await?;

	// Opt-in upstream test staging (`LandTestMode`): after every product phase
	// has run, so no product pass or rewrite ever sees test modules. The stage
	// writes only into the staging tree (`Paths.Target` is the staging root)
	// and adds the compiled test roots plus the `vs/land-test` harness and
	// manifest; the swap below still publishes the tree atomically. With the
	// gate off this block is skipped and the staged tree is exactly the product
	// tree it was before this module existed.
	#[cfg(feature = "TestStage")]
	if TestMode {
		crate::Test::Stage::Run::Fn(&Paths, &Profile.Config).await?;
	}

	// Only now, with every phase green, does the new tree replace the old one.
	Staging::Swap::Fn(Final, StagingRoot, Previous)?;

	// Record who produced the tree's placed artefacts, at which profile and
	// under which freeze lock: a ready `.app` can then answer which code made
	// each dependency. A store that is absent is left absent.
	let Store = Hosted::File::Reads::Workspace_Root::Fn(
		&std::env::current_dir()
			.unwrap_or_else(|_| std::path::PathBuf::from(".")),
	)
	.unwrap_or_else(|| std::path::PathBuf::from("../.."))
	.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Store = Store.as_path();

	if crate::Model::Fact::Legacy::Fn() && Store.is_file() {
		let Variant = Hosted::Environment::Typed::ReadProductFlavor()
			.unwrap_or_default();

		let Lock =
			Store::Knowledge::ProducedBy::Lock_Digest::Fn(Store, &Variant);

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
					match Store::Knowledge::ProducedBy::Record::Fn(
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

	let _ = Hosted::Scan::Cache::Collect_After_Write(
		&crate::Fact::Manifest::Land_Root(),
	);

	Ok(())
}

/// Remove every test-only artifact a previous test-staged tree left behind in
/// the staging root: the `vs/land-test` harness, every `test`/`tests` output
/// directory and `*.test.*` / `*.integrationTest.*` module under `out/vs`, the
/// `src/` fixture overlay, `test-runtime/` and `test-runtime.json`. Product
/// outputs are untouched. When none of the test-only markers exists the walk
/// is skipped, so a normal product build pays only a few path probes.
fn Purge_Test_Artifacts(Target: &str) -> anyhow::Result<()> {
	let Root = std::path::Path::new(Target);

	if !Root.is_dir() {
		return Ok(());
	}

	let Markers = [
		Root.join("out/vs/land-test"),
		Root.join("src"),
		Root.join("test-runtime"),
		Root.join("test-runtime.json"),
	];

	if !Markers.iter().any(|Each| Each.exists()) {
		return Ok(());
	}

	for Each in &Markers {
		if Each.is_dir() {
			std::fs::remove_dir_all(Each).map_err(|Cause| {
				anyhow::anyhow!(
					"cannot purge stale test artifact {}: {Cause}",
					Each.display()
				)
			})?;
		} else if Each.is_file() {
			std::fs::remove_file(Each).map_err(|Cause| {
				anyhow::anyhow!(
					"cannot purge stale test artifact {}: {Cause}",
					Each.display()
				)
			})?;
		}
	}

	let Vs = Root.join("out/vs");

	if Vs.is_dir() {
		let mut Dirs: Vec<std::path::PathBuf> = Vec::new();

		let mut Files: Vec<std::path::PathBuf> = Vec::new();

		for Entry in walkdir::WalkDir::new(&Vs)
			.into_iter()
			.filter_entry(|Entry| Entry.file_name() != "node_modules")
		{
			let Ok(Entry) = Entry else {
				continue;
			};

			let Name = Entry.file_name().to_string_lossy().into_owned();

			if Entry.file_type().is_dir() {
				if Name == "test" || Name == "tests" {
					Dirs.push(Entry.path().to_path_buf());
				}
			} else if Entry.file_type().is_file() && Is_Test_Module(&Name) {
				Files.push(Entry.path().to_path_buf());
			}
		}

		// Shallowest first: removing an outer test directory removes its
		// nested ones, and a later nested path no longer exists.
		Dirs.sort_by(|A, B| {
			A.components()
				.count()
				.cmp(&B.components().count())
				.then_with(|| A.cmp(B))
		});

		for Each in Dirs {
			if Each.starts_with(&Vs) && Each.is_dir() {
				std::fs::remove_dir_all(&Each).map_err(|Cause| {
					anyhow::anyhow!(
						"cannot purge stale test output {}: {Cause}",
						Each.display()
					)
				})?;
			}
		}

		for Each in Files {
			if Each.starts_with(&Vs) && Each.is_file() {
				std::fs::remove_file(&Each).map_err(|Cause| {
					anyhow::anyhow!(
						"cannot purge stale test module {}: {Cause}",
						Each.display()
					)
				})?;
			}
		}
	}

	Ok(())
}

/// Whether a compiled file name is a test module (or its source map).
fn Is_Test_Module(Name: &str) -> bool {
	let Base = Name.strip_suffix(".map").unwrap_or(Name);

	[
		".test.js",
		".test.mjs",
		".test.cjs",
		".integrationTest.js",
		".integrationTest.mjs",
		".integrationTest.cjs",
	]
	.iter()
	.any(|Suffix| Base.ends_with(*Suffix))
}

#[cfg(test)]
mod Tests {
	use super::Purge_Test_Artifacts;

	fn Write(Root: &std::path::Path, Relative: &str) {
		let At = Root.join(Relative);

		if let Some(Parent) = At.parent() {
			std::fs::create_dir_all(Parent).expect("mkdir");
		}

		std::fs::write(&At, "x").expect("write");
	}

	#[test]
	fn Additive_Product_Build_Purges_Stale_Test_Artifacts() {
		let Directory = tempfile::tempdir().expect("tempdir");

		let Root = Directory.path();

		// Product outputs that must survive.
		for Keep in [
			"out/vs/base/common/strings.js",
			"out/vs/workbench/browser/media/contest.css",
			"node_modules/product/index.js",
			"serve.js",
		] {
			Write(Root, Keep);
		}

		// Stale test-only artifacts from a previous test-staged tree.
		for Gone in [
			"out/vs/land-test/manifest.json",
			"out/vs/land-test/runner.js",
			"out/vs/base/test/common/strings.test.js",
			"out/vs/base/test/common/strings.test.js.map",
			"out/vs/sessions/test/web.test.js",
			"out/vs/base/common/strings.test.js",
			"out/vs/base/common/strings.integrationTest.js",
			"src/vs/code/browser/workbench/callback.html",
			"test-runtime.json",
			"test-runtime/node_modules/jschardet/package.json",
		] {
			Write(Root, Gone);
		}

		Purge_Test_Artifacts(&Root.to_string_lossy()).expect("purge");

		for Keep in [
			"out/vs/base/common/strings.js",
			"out/vs/workbench/browser/media/contest.css",
			"node_modules/product/index.js",
			"serve.js",
		] {
			assert!(Root.join(Keep).is_file(), "{Keep} must survive");
		}

		for Gone in [
			"out/vs/land-test",
			"out/vs/base/test",
			"out/vs/sessions/test",
			"out/vs/base/common/strings.test.js",
			"out/vs/base/common/strings.integrationTest.js",
			"src",
			"test-runtime",
			"test-runtime.json",
		] {
			assert!(!Root.join(Gone).exists(), "{Gone} must be purged");
		}

		// A second purge on the clean product tree is a no-op.
		Purge_Test_Artifacts(&Root.to_string_lossy()).expect("second purge");

		assert!(Root.join("out/vs/base/common/strings.js").is_file());
	}
}

use crate::{
	Artifact,
	Compiler,
	Configuration,
	Extension,
	Layout,
	Server::{
		Carry,
		Dependency,
		Gate::{
			Exclude::Const as Exclude,
			Lean::Const as Lean,
			Needed_Sides::Fn as Needed_Sides,
			Product::Fn as Product,
		},
		Generated,
		Map,
		Staging,
	},
};
