//! # CLI::Run::Watch::Pipeline: the one action a changed file triggers
//!
//! ## Contract
//!
//! - `Kind`: the owner of a changed path - `Vscode(File)` (a pinned Editor
//!   TypeScript module), `Rewrite(File)` (a Rest rewrite program, polyfill or
//!   stylesheet), `Rest(File)` (a non-Rewrite Rest compiler source),
//!   `Package(Name)` (a turbo workspace package) or `Rust` (the Mountain Rust
//!   tree).
//! - `Classify(Land, Packages, Path) -> Option<Kind>`: maps a changed path to
//!   its owner (`Vscode` under `Dependency/Microsoft/Dependency/Editor/src`,
//!   `Rewrite` under `Element/Rest/Configuration/Source/Rewrite`, `Rust` under
//!   `Rest` for any other `.ts`/`.tsx`/`.mts`/`.cts`/`.jsx`/`.rs` under
//!   `Element/Rest/Configuration/Source` and for `Element/Rest/Cargo.toml` or
//!   `Element/Rest/Configuration/Build.rs`, `Rust` under
//!   `Element/Mountain` with the `Target`, `node_modules`, `Documentation`,
//!   `Configuration/Generated` and `Configuration/Source/Generated` subtrees
//!   ignored by slash-normalised path, else the workspace package whose turbo
//!   inputs contain it); `None` when nothing owns it.
//! - When `TauriDev` is set to a true value, Mountain Rust paths classify as
//!   `None`: Tauri's own dev watcher rebuilds and restarts the app, so Rest's
//!   live loop must not hold the Cargo build lock or race that rebuild.
//! - `Runner`: the live action set - `Land`, `Dev` (the live payload directory
//!   exported as `RestPayloadDir`) and the product policy
//!   (`Server::Product::Fn`, behind a lock so a stylesheet change can refresh
//!   its `Drag` selectors).
//! - `Runner::Apply(&self, Kind) -> Result<(), String>`:
//!   - `Vscode`: compiles the one file into the Rest tree (`Compiler::Run::One`
//!     under the tree profile), then realises the module with the product
//!     policy and writes the realised bytes when they differ.
//!   - `Rewrite`: compiles the changed TS with OXC (`Transpile::Fn`) into the
//!     live payload directory (a `Polyfill/` helper re-bundles every polyfill
//!     entry through Rolldown with the Wind alias, `Program/` plain) or copies
//!   a changed stylesheet, then recompiles every module a rewrite family owns
//!   (`Owned_Modules`: both workbench entries, the program-set modules, icon,
//!   output-folder, terminal, webview element and worker caller modules) from
//!   source and realises them so the live payload/program is applied to a
//!   clean base (the markers would otherwise keep the old bytes). A changed
//!   stylesheet also re-extracts the drag/no-drag selectors from the tree
//!   (`Rewrite::Drag::Extract` over `Out`, the root the tree build reads) into
//!   the product policy and, when the selectors changed, recompiles the `Drag`
//!   titlebar modules and re-runs the tree rewrites so the rendered selector
//!   lists follow the sheet instead of staying at their first-run values.
//!   - `Package`: runs turbo's `prepublishOnly` for `@codeeditorland/sky...`
//!     and the changed package (`--filter=<name>...`), which recompiles Sky and
//!     its dependencies. Passes `Increment` as the digest of the Rest tree
//!     (`Store::Publish::Digest`) so `__INCREMENT__` - the service worker cache
//!     name - changes with the scripts and a new worker installs them.
//!   - `Rust`: runs `cargo build -p Mountain` so the debug binary is refreshed
//!     (a Tauri dev session restarts the app).
//!   - `Rest`: runs `cargo build -p Rest` so the compiler binary is refreshed;
//!     the running watcher keeps the old binary until it is restarted (and on
//!     Windows the link fails while that binary is running, which is reported
//!     and keeps the loop alive).
//! - `Apply_Tree_Rewrites(&self) -> Result<usize, String>`: runs the file-level
//!   rewrites (`Builtin`, `Search`, `Telemetry`, `ExtHostShim`, `Asset`), the
//!   payload pass (`Payload::Files`: stylesheet payloads and the
//!   `pre/index.html` webview shell), the accessor pass (`Expose::Files`:
//!   writes `vs/workbench/browser/CELExposeAccessor.js`) and the substitute
//!   pass (`Substitute::Install::Fn`: the telemetry, update and
//!   extension-gallery providers, the same call `Server::Fn` makes) over the
//!   tree; returns how many files changed. Re-running it after a live compile
//!   restores the substitute modules a watched source edit overwrote.
//! - Refuses a failed compile or command as `Err(String)`; the caller reports
//!   it and keeps watching.
//!
//! ## Limits
//!
//! - `Vscode` compiles only the changed module; importers are served as
//!   compiled and resolve the new file at reload.
//! - `Package` relies on turbo's own input hashing; it passes no `--force`.
//! - `Rewrite` recompiles the modules the rewrite families declare; a program
//!   that owns a module outside that list needs it compiled from source by
//!   hand.
//! - A stylesheet change re-extracts the drag selectors from the compiled tree
//!   `Out`; the live `Dev/Style` sheet reaches that tree only through
//!   `Payload::Files`.
//! - A `Rest` rebuild refreshes the binary on disk but does not restart the
//!   running watcher, so the new compiler code takes effect on the next start.

use std::{
	path::{Path, PathBuf},
	process::Command,
};

use crate::{Compiler, Configuration, Server};
use super::Root;

/// The owner of one changed path.
pub enum Kind {
	/// A pinned Editor TypeScript module.
	Vscode(PathBuf),

	/// A Rest rewrite program, polyfill or stylesheet.
	Rewrite(PathBuf),

	/// A non-Rewrite Rest compiler source (Rust, TypeScript or manifest).
	Rest(PathBuf),

	/// A turbo workspace package.
	Package(String),

	/// The Mountain Rust tree.
	Rust,
}

/// Map a changed path to the action that owns it.
pub fn Classify(
	Land:&Path,

	Packages:&[Root::Package],

	Path:&Path,
) -> Option<Kind> {
	if Path
		.starts_with(&Land.join("Dependency/Microsoft/Dependency/Editor/src"))
	{
		return match Path.extension().and_then(|Each| Each.to_str()) {
			Some("ts" | "tsx" | "mts" | "cts") => {
				Some(Kind::Vscode(Path.to_path_buf()))
			},

			_ => None,
		};
	}

	if Path.starts_with(&Land.join("Element/Rest/Configuration/Source/Rewrite"))
	{
		return match Path.extension().and_then(|Each| Each.to_str()) {
			Some("ts" | "cts" | "css") => {
				Some(Kind::Rewrite(Path.to_path_buf()))
			},

			_ => None,
		};
	}

	if Path.starts_with(&Land.join("Element/Rest/Configuration/Source"))
	{
		return match Path.extension().and_then(|Each| Each.to_str()) {
			Some("ts" | "tsx" | "mts" | "cts" | "jsx" | "rs") => {
				Some(Kind::Rest(Path.to_path_buf()))
			},

			_ => None,
		};
	}

	if Path == Land.join("Element/Rest/Cargo.toml").as_path()
		|| Path == Land.join("Element/Rest/Configuration/Build.rs").as_path()
	{
		return Some(Kind::Rest(Path.to_path_buf()));
	}

	if Path.starts_with(&Land.join("Element/Mountain")) {
		if matches!(
			std::env::var("TauriDev")
				.ok()
				.as_deref()
				.map(str::trim)
				.map(str::to_ascii_lowercase)
				.as_deref(),
			Some("1" | "true" | "on" | "yes")
		) {
			return None;
		}

		let Text = Path.to_string_lossy().replace('\\', "/");

		if Text.contains("/Target/")
			|| Text.contains("/node_modules/")
			|| Text.contains("/Documentation/")
			|| Text.contains("/Configuration/Generated/")
			|| Text.contains("/Configuration/Source/Generated/")
		{
			return None;
		}

		let Name = Path.file_name().and_then(|Each| Each.to_str());

		let Extension = Path.extension().and_then(|Each| Each.to_str());

		if Extension == Some("rs")
			|| Name == Some("Cargo.toml")
			|| Path.ends_with("Configuration/Build.rs")
			|| (Path.starts_with(
				Land.join("Element/Mountain/Configuration/Source"),
			) && matches!(Extension, Some("ts" | "tsx" | "mts" | "cts")))
		{
			return Some(Kind::Rust);
		}

		return None;
	}

	for Package in Packages {
		if Path.starts_with(&Package.Dir) && Root::Watched(Package, Path) {
			return Some(Kind::Package(Package.Name.clone()));
		}
	}

	None
}

/// The tree-relative modules the rewrite families own: both workbench entries,
/// the program-set modules (`Rewrite::Program::Owned_Modules`), the icon,
/// output-folder, terminal, webview element and worker caller modules. One
/// list so a live program change recompiles every module a family could have
/// rewritten from a clean base.
fn Owned_Modules() -> Vec<String> {
	let mut Out:Vec<String> = vec![
		String::from("vs/code/electron-browser/workbench/workbench.js"),
		String::from("vs/code/browser/workbench/workbench.js"),
	];

	Out.extend(crate::Rewrite::Program::Owned_Modules());

	Out.extend(
		crate::Rewrite::Icon::Modules.iter().map(|Each| Each.to_string()),
	);

	Out.push(String::from(crate::Rewrite::OutputFolder::Owned));

	Out.push(String::from(crate::Rewrite::Terminal::Owned));

	Out.extend(
		crate::Rewrite::Webview::Modules.iter().map(|Each| Each.to_string()),
	);

	Out.extend(
		crate::Rewrite::Worker::Modules.iter().map(|Each| Each.to_string()),
	);

	Out.sort();

	Out.dedup();

	Out
}

/// The tree-relative modules the `Drag` program set owns: both titlebar
/// parts carry the extracted drag/no-drag selector lists
/// (`Rewrite::Program` `Sets`).
const Drag_Modules:[&str; 2] = [
	"vs/workbench/browser/parts/titlebar/titlebarPart.js",
	"vs/sessions/browser/parts/titlebarPart.js",
];

/// The live action set for one workspace.
pub struct Runner {
	/// The Land root.
	pub Land:PathBuf,

	/// The live payload directory (`RestPayloadDir`).
	pub Dev:PathBuf,

	/// The live-reload port.
	pub Port:u16,

	/// The product policy (`Defines`, `Drag`, `Disable`, `DisableUIFixes`),
	/// behind a lock so a stylesheet change can refresh `Drag`.
	pub Product:std::sync::RwLock<Server::Product::Struct>,

	/// The Sky shell variant the turbo `prepublishOnly` env carries.
	pub Variant:Option<String>,
}

impl Runner {
	/// Build the runner for `Land` and `Dev`, resolving the product policy
	/// once.
	pub fn New(
		Land:PathBuf,

		Dev:PathBuf,

		Port:u16,

		Variant:Option<String>,
	) -> Self {
		let Out = Land.join("Element/Rest/Target/Microsoft/VSCode/out");

		Self {
			Land,

			Dev,

			Port,

			Product:std::sync::RwLock::new(Server::Product::Fn(
				&Out,
				Flag!("Disable"),
				Flag!("DisableUIFixes"),
			)),

			Variant,
		}
	}

	/// The pinned Editor source root.
	fn Src(&self) -> PathBuf {
		self.Land.join("Dependency/Microsoft/Dependency/Editor/src")
	}

	/// The Rest tree's compiled output root.
	fn Out(&self) -> PathBuf {
		self.Land.join("Element/Rest/Target/Microsoft/VSCode/out")
	}

	/// The pinned Editor root the compile profile reads its tsconfig from.
	fn Dependency(&self) -> PathBuf {
		self.Land.join("Dependency/Microsoft/Dependency/Editor")
	}

	/// Bundle the shell polyfills into the live payload directory so the
	/// transform has them before the first polyfill edit (they are no longer
	/// embedded in the Rest binary; `Server::Polyfill` bundles them into the
	/// tree at tree-build time).
	pub fn Seed_Polyfills(&self) -> Result<usize, String> {
		let Source = self
			.Land
			.join("Element/Rest/Configuration/Source/Rewrite/Polyfill");

		let Wind = self.Land.join("Element/Wind");

		let Out = self.Dev.join("Polyfill");

		let mut Count = 0;

		for Name in crate::Server::Polyfill::Names {
			crate::Bundler::Build(
				&self.Land,
				&Source.join(format!("{Name}.ts")),
				&Out.join(format!("{Name}.js")),
				true,
				Some(&Wind),
			)?;

			Count += 1;
		}

		Ok(Count)
	}

	/// The compiler the tree is built with (same profile as `Server::Fn`).
	fn Compiler(&self) -> Compiler::Struct {
		let Dependency = self.Dependency();

		let Profile = Configuration::Profile::Fn(
			&Dependency.to_string_lossy(),
			Flag!("SourceMaps"),
			Flag!("Minify"),
			Flag!("StripComments"),
			Flag!("Mangle"),
		);

		Compiler::Struct::Fn(Profile.Config)
	}

	/// Compile one pinned Editor module into the Rest tree.
	fn Compile(&self, File:&Path) -> Result<(), String> {
		let Compiler = self.Compiler();

		let Src = self.Src().to_string_lossy().to_string();

		let Out = self.Out().to_string_lossy().to_string();

		Compiler::Run::One::Fn(
			&Compiler,
			&File.to_string_lossy().to_string(),
			&Src,
			&Out,
		)
		.map_err(|Each| format!("{}: {}", Each.File, Each.Cause))
	}

	/// Realise one module in the Rest tree and write the result when changed.
	fn Realize_File(&self, Module:&str) -> Result<(), String> {
		let At = self.Out().join(Module);

		let Ok(Text) = std::fs::read_to_string(&At) else {
			return Ok(());
		};

		let Product = self
			.Product
			.read()
			.map_err(|_| String::from("product lock poisoned"))?;

		match Product.Realize(Module, &Text) {
			crate::Realize::Outcome::Realized(Next) => {
				if Next != Text {
					std::fs::write(&At, Next)
						.map_err(|Each| format!("write {Module}: {Each}"))?;
				}
			},

			crate::Realize::Outcome::Unchanged
			| crate::Realize::Outcome::NotOwned => {},

			crate::Realize::Outcome::Refused(Reason) => {
				return Err(format!("realize {Module}: {Reason}"));
			},
		}

		Ok(())
	}

	/// Apply the file-level rewrites that own one module each (`Builtin`,
	/// `Search`, `Telemetry`), the payload pass (`Payload::Files`) and the
	/// accessor pass (`Expose::Files`) and the substitute pass
	/// (`Substitute::Install`) to the tree; returns how many files changed.
	pub fn Apply_Tree_Rewrites(&self) -> Result<usize, String> {
		let Out = self.Out();

		let Disable = Flag!("Disable");

		// The substitute pass replaces the upstream telemetry, update and
		// extension-gallery modules. A watched compile of one of those
		// upstream sources writes the plain compiled module back, so the
		// providers must be reinstalled here exactly as `Server::Fn` does at
		// tree-build time, before the file-level rewrites run over the tree.
		let Substitutes = crate::Substitute::Install::Fn(&Out, Disable);

		for Each in &Substitutes.Refused {
			println!("refused\tsubstitute: {}", Each);
		}

		let Builtins = crate::Rewrite::Builtin::Files(&Out, Disable);

		let Searches = crate::Rewrite::Search::Files(&Out, Disable);

		let Telemetry = crate::Rewrite::Telemetry::Files(&Out, Disable);

		let ExtHostShim = crate::Rewrite::ExtHostShim::Files(&Out, Disable);

		let Asset = crate::Rewrite::Asset::Files(&Out, Disable);

		let Payloads = crate::Rewrite::Payload::Files(
			&Out,
			Disable,
			Flag!("DisableUIFixes"),
		);

		let Accessor = crate::Expose::Files(&Out, Disable);

		Ok(Builtins.Written.len()
			+ Searches.Written.len()
			+ Telemetry.Written.len()
			+ ExtHostShim.Written.len()
			+ Asset.Written.len()
			+ Payloads.Written.len()
			+ Accessor.Written.len()
			+ Substitutes.Written.len())
	}

	/// Compile one pinned Editor module and realise it.
	fn Vscode(&self, File:&Path) -> Result<(), String> {
		self.Compile(File)?;

		let Src = self.Src();

		let Ok(Relative) = File.strip_prefix(&Src) else {
			return Ok(());
		};

		self.Realize_File(
			&Relative.with_extension("js").to_string_lossy().replace('\\', "/"),
		)?;

		// The one-module rewrites (`Builtin`, `Search`, `Telemetry`) are
		// marker-guarded file passes; re-run them so a recompiled module gets
		// its patch back.
		self.Apply_Tree_Rewrites()?;

		Ok(())
	}

	/// Rebuild the live payload for one Rest rewrite source.
	fn Rewrite(&self, File:&Path) -> Result<(), String> {
		let Rewrite =
			self.Land.join("Element/Rest/Configuration/Source/Rewrite");

		let Relative =
			File.strip_prefix(&Rewrite).map_err(|Each| Each.to_string())?;

		let Text = Relative.to_string_lossy().replace('\\', "/");

		if Text.ends_with(".css") {
			let Dest = self.Dev.join("Style").join(
				File.file_name().and_then(|Each| Each.to_str()).ok_or_else(
					|| format!("{}: no file name", File.display()),
				)?,
			);

			if let Some(Parent) = Dest.parent() {
				std::fs::create_dir_all(Parent)
					.map_err(|Each| Each.to_string())?;
			}

			std::fs::copy(File, &Dest).map_err(|Each| Each.to_string())?;

			let Sheets = crate::Rewrite::Payload::Files(
				&self.Out(),
				Flag!("Disable"),
				Flag!("DisableUIFixes"),
			);

			println!(
				"[watch] stylesheets written={} unchanged={}",
				Sheets.Written.len(),
				Sheets.Unchanged
			);

			// The sheet is now in the tree: re-extract the drag/no-drag
			// selectors it may declare so the `Drag` program stops rendering
			// the first-run lists for the rest of the watch session.
			self.Refresh_Drag()?;

			return Ok(());
		}

		if Text.starts_with("Polyfill/") {
			// A shared helper (`Claim.ts`, `Tauri.ts`, ...) is not a payload
			// entry: bundle every entry so the change reaches the four bundles
			// `Payload::Entries` reads.
			let Count = self.Seed_Polyfills()?;

			println!("[watch] polyfills {Count} bundle(s) written");
		} else {
			let Dest = match Text.strip_prefix("Program/") {
				Some(Rest) => {
					self.Dev.join("Program").join(Rest).with_extension("js")
				},

				None => {
					self.Dev.join("Program").join(Relative).with_extension("js")
				},
			};

			if let Some(Parent) = Dest.parent() {
				std::fs::create_dir_all(Parent)
					.map_err(|Each| Each.to_string())?;
			}

			crate::Bundler::Build(&self.Land, File, &Dest, false, None)?;
		}

		// Recompile every module a rewrite family owns from source so the live
		// payload/program applies to a base without the previous markers.
		for Module in Owned_Modules() {
			let Source = self.Src().join(&Module).with_extension("ts");

			if !Source.is_file() {
				continue;
			}

			self.Compile(&Source)?;

			self.Realize_File(&Module)?;
		}

		// The one-module rewrites (`Builtin`, `Search`, `Telemetry`) read their
		// live program from `RestPayloadDir`; re-run them (and the payload
		// pass, which also patches `pre/index.html`) so an edited program
		// reaches the tree without a Rest rebuild.
		self.Apply_Tree_Rewrites()?;

		Ok(())
	}

	/// Re-extract the drag/no-drag selectors from the tree's stylesheets
	/// (`Rewrite::Drag::Extract` over `Out`, the root `Server::Product::Fn`
	/// reads) into the product policy; when they changed, recompile the
	/// `Drag` titlebar modules from source and re-run the tree rewrites so
	/// their rendered selector lists follow the sheet.
	fn Refresh_Drag(&self) -> Result<(), String> {
		let Selectors = crate::Rewrite::Drag::Extract(&self.Out());

		let Changed = {
			let mut Product = self
				.Product
				.write()
				.map_err(|_| String::from("product lock poisoned"))?;

			let Changed = Product.Drag != Selectors;

			Product.Drag = Selectors;

			Changed
		};

		if !Changed {
			return Ok(());
		}

		println!("[watch] drag selectors re-extracted");

		for Module in Drag_Modules {
			let Source = self.Src().join(Module).with_extension("ts");

			if !Source.is_file() {
				continue;
			}

			self.Compile(&Source)?;

			self.Realize_File(Module)?;
		}

		// Recompiling from source drops the one-module markers; re-run the
		// tree rewrites so they land again.
		self.Apply_Tree_Rewrites()?;

		Ok(())
	}

	/// The raw build identity the turbo packages receive as `Increment`: the
	/// digest of the Rest tree's compiled modules, so every rebuilt script set
	/// gets a new service worker cache name. The canonical `__INCREMENT__`
	/// shape is resolved by `Common::Build::Increment`; `None` leaves the
	/// provider's fallback in charge.
	fn Increment(&self) -> Option<String> {
		Store::Publish::Digest(&self.Out())
			.ok()
			.filter(|Digest| !Digest.is_empty())
	}

	/// Re-run turbo's `prepublishOnly` for Sky and the changed package.
	async fn Package(&self, Name:&str) -> Result<(), String> {
		let Land = self.Land.clone();

		let Name = Name.to_string();

		let Variant = self.Variant.clone();

		let Increment = self.Increment();

		let (Final, Dev, Track, Defines) = {
			let mut Env:std::collections::HashMap<String, String> =
				std::env::vars().collect();

			if let Some(Increment) = Increment.as_deref() {
				Env.insert("Increment".to_string(), Increment.to_string());
			}

			(
				Common::Build::Increment::Resolve(&Env),
				Common::Build::Dev::Resolve(&Env),
				Common::Build::Dev::Track(&Env),
				Common::Build::Define::Json(&Env),
			)
		};

		tokio::task::spawn_blocking(move || {
			let mut Command = Command::new(Program("pnpm"));

			Command
				.current_dir(&Land)
				.args(["exec", "turbo", "run", "prepublishOnly"])
				.arg("--framework-inference=false")
				.arg("--filter=@codeeditorland/sky...")
				.arg(format!("--filter={Name}..."))
				.env("NODE_OPTIONS", "--max-old-space-size=16384");

			if let Some(Increment) = Increment.as_deref() {
				Command.env("Increment", Increment);
			}

			Command.env("__INCREMENT__", &Final);

			Command.env("__DEV__", Dev.to_string());

			Command.env("__TRACK_DISPOSABLES__", Track.to_string());

			Command.env("__LAND_DEFINES__", &Defines);

			if let Some(Variant) = Variant.as_deref() {
				Command.env("Variant", Variant);
			}

			let Status =
				Command.status().map_err(|Each| format!("turbo: {Each}"))?;

			match Status.success() {
				true => Ok(()),

				false => {
					Err(format!(
						"turbo prepublishOnly failed for {Name} ({Status})"
					))
				},
			}
		})
		.await
		.map_err(|Each| format!("turbo task: {Each}"))?
	}

	/// Rebuild Mountain's Rust binary.
	async fn Rust(&self) -> Result<(), String> {
		let Land = self.Land.clone();

		tokio::task::spawn_blocking(move || {
			let Status = Command::new("cargo")
				.current_dir(&Land)
				.args(["build", "-p", "Mountain"])
				.status()
				.map_err(|Each| format!("cargo: {Each}"))?;

			match Status.success() {
				true => Ok(()),

				false => {
					Err(format!("cargo build -p Mountain failed ({Status})"))
				},
			}
		})
		.await
		.map_err(|Each| format!("cargo task: {Each}"))?
	}

	/// Rebuild the Rest compiler binary.
	async fn Rest(&self) -> Result<(), String> {
		let Land = self.Land.clone();

		tokio::task::spawn_blocking(move || {
			let Status = Command::new("cargo")
				.current_dir(&Land)
				.args(["build", "-p", "Rest"])
				.status()
				.map_err(|Each| format!("cargo: {Each}"))?;

			match Status.success() {
				true => Ok(()),

				false => {
					Err(format!("cargo build -p Rest failed ({Status})"))
				},
			}
		})
		.await
		.map_err(|Each| format!("cargo task: {Each}"))?
	}

	/// Run the action for one changed owner.
	pub async fn Apply(&self, Kind:&Kind) -> Result<(), String> {
		match Kind {
			Kind::Vscode(File) => self.Vscode(File),

			Kind::Rewrite(File) => self.Rewrite(File),

			Kind::Rest(_) => self.Rest().await,

			Kind::Package(Name) => self.Package(Name).await,

			Kind::Rust => self.Rust().await,
		}
	}
}

/// Resolve a bare command name through `PATH` and `PATHEXT` so Windows finds
/// `pnpm.cmd`; `std::process::Command` cannot launch a bare `.cmd` name.
fn Program(Name:&str) -> String {
	if cfg!(not(windows)) {
		return Name.to_string();
	}

	let Some(Search) = std::env::var_os("PATH") else {
		return Name.to_string();
	};

	let Extensions = std::env::var("PATHEXT")
		.unwrap_or_else(|_| String::from(".COM;.EXE;.BAT;.CMD"));

	for Directory in std::env::split_paths(&Search) {
		for Extension in Extensions.split(';') {
			let Extension = Extension.trim();

			if Extension.is_empty() {
				continue;
			}

			let Candidate = Directory
				.join(format!("{Name}{}", Extension.to_ascii_lowercase()));

			if Candidate.is_file() {
				return Candidate.to_string_lossy().into_owned();
			}
		}
	}

	Name.to_string()
}
