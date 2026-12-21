//! # CLI::Run::Watch::Pipeline: the one action a changed file triggers
//!
//! ## Contract
//!
//! - `Kind`: the owner of a changed path - `Vscode(File)` (a pinned Editor
//!   TypeScript module), `Rewrite(File)` (a Rest rewrite program, polyfill or
//!   stylesheet), `Package(Name)` (a turbo workspace package) or `Rust` (the
//!   Mountain Rust tree).
//! - `Classify(Land, Packages, Path) -> Option<Kind>`: maps a changed path to
//!   its owner (`Vscode` under `Dependency/Microsoft/Dependency/Editor/src`,
//!   `Rewrite` under `Element/Rest/Configuration/Source/Rewrite`, `Rust` under
//!   `Element/Mountain`, else the workspace package whose turbo inputs contain
//!   it); `None` when nothing owns it.
//! - `Runner`: the live action set - `Land`, `Dev` (the live payload directory
//!   exported as `RestPayloadDir`) and the product policy
//!   (`Server::Product::Fn`).
//! - `Runner::Apply(&self, Kind) -> Result<(), String>`:
//!   - `Vscode`: compiles the one file into the Rest tree (`Compiler::Run::One`
//!     under the tree profile), then realises the module with the product
//!     policy and writes the realised bytes when they differ.
//!   - `Rewrite`: compiles the changed TS with esbuild into the live payload
//!     directory (`Polyfill/` bundled with the Wind alias, `Program/` plain) or
//!     copies a changed stylesheet, then recompiles both workbench entries from
//!     their TS source and realises them so the live payload is prepended (the
//!     markers would otherwise leave the old payload in place).
//!   - `Package`: runs turbo's `prepublishOnly` for `@codeeditorland/sky...`
//!     and the changed package (`--filter=<name>...`), which recompiles Sky and
//!     its dependencies.
//!   - `Rust`: runs `cargo build -p Mountain` so the debug binary is refreshed
//!     (a Tauri dev session restarts the app).
//! - Refuses a failed compile or command as `Err(String)`; the caller reports
//!   it and keeps watching.
//!
//! ## Limits
//!
//! - `Vscode` compiles only the changed module; importers are served as
//!   compiled and resolve the new file at reload.
//! - `Package` relies on turbo's own input hashing; it passes no `--force`.
//! - `Rewrite` recompiles the two workbench entries only; a changed program
//!   that owns another module needs that module compiled from source by hand.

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
	let Vscode = Land.join("Dependency/Microsoft/Dependency/Editor/src");

	let Rewrite = Land.join("Element/Rest/Configuration/Source/Rewrite");

	let Mountain = Land.join("Element/Mountain");

	if Path.starts_with(&Vscode) {
		return match Path.extension().and_then(|Each| Each.to_str()) {
			Some("ts" | "tsx" | "mts" | "cts") => {
				Some(Kind::Vscode(Path.to_path_buf()))
			},

			_ => None,
		};
	}

	if Path.starts_with(&Rewrite) {
		return match Path.extension().and_then(|Each| Each.to_str()) {
			Some("ts" | "cts" | "css") => {
				Some(Kind::Rewrite(Path.to_path_buf()))
			},

			_ => None,
		};
	}

	if Path.starts_with(&Mountain) {
		let Text = Path.to_string_lossy();

		if Text.contains("/Target/")
			|| Text.contains("/node_modules/")
			|| Text.contains("/Documentation/")
		{
			return None;
		}

		let Name = Path.file_name().and_then(|Each| Each.to_str());

		if Path.extension().and_then(|Each| Each.to_str()) == Some("rs")
			|| Name == Some("Cargo.toml")
			|| Path.ends_with("Configuration/Build.rs")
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

/// The live action set for one workspace.
pub struct Runner {
	/// The Land root.
	pub Land:PathBuf,

	/// The live payload directory (`RestPayloadDir`).
	pub Dev:PathBuf,

	/// The live-reload port.
	pub Port:u16,

	/// The product policy (`Defines`, `Drag`, `Disable`, `DisableUIFixes`).
	pub Product:Server::Product::Struct,
}

impl Runner {
	/// Build the runner for `Land` and `Dev`, resolving the product policy
	/// once.
	pub fn New(Land:PathBuf, Dev:PathBuf, Port:u16) -> Self {
		let Out = Land.join("Element/Rest/Target/Microsoft/VSCode/out");

		let Product = Server::Product::Fn(
			&Out,
			Flag!("Disable"),
			Flag!("DisableUIFixes"),
		);

		Self { Land, Dev, Port, Product }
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

	/// The esbuild binary: the workspace one when present, else PATH.
	fn Esbuild(&self) -> PathBuf {
		let Local = self.Land.join("node_modules/esbuild/bin/esbuild");

		match Local.is_file() {
			true => Local,

			false => PathBuf::from("esbuild"),
		}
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

		let File_Text = File.to_string_lossy().to_string();

		Compiler::Run::One::Fn(&Compiler, &File_Text, &Src, &Out)
			.map_err(|Each| format!("{}: {}", Each.File, Each.Cause))
	}

	/// Realise one module in the Rest tree and write the result when changed.
	fn Realize_File(&self, Module:&str) -> Result<(), String> {
		let At = self.Out().join(Module);

		let Ok(Text) = std::fs::read_to_string(&At) else {
			return Ok(());
		};

		match self.Product.Realize(Module, &Text) {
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

	/// Compile one pinned Editor module and realise it.
	fn Vscode(&self, File:&Path) -> Result<(), String> {
		self.Compile(File)?;

		let Src = self.Src();

		let Ok(Relative) = File.strip_prefix(&Src) else {
			return Ok(());
		};

		let Module =
			Relative.with_extension("js").to_string_lossy().replace('\\', "/");

		self.Realize_File(&Module)
	}

	/// Rebuild the live payload for one Rest rewrite source.
	fn Rewrite(&self, File:&Path) -> Result<(), String> {
		let Rewrite =
			self.Land.join("Element/Rest/Configuration/Source/Rewrite");

		let Relative =
			File.strip_prefix(&Rewrite).map_err(|Each| Each.to_string())?;

		let Text = Relative.to_string_lossy().replace('\\', "/");

		if Text.ends_with(".css") {
			let Name = File
				.file_name()
				.and_then(|Each| Each.to_str())
				.ok_or_else(|| format!("{}: no file name", File.display()))?;

			let Dest = self.Dev.join("Style").join(Name);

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

			return Ok(());
		}

		let Dest = match Text.strip_prefix("Polyfill/") {
			Some(Rest) => {
				self.Dev.join("Polyfill").join(Rest).with_extension("js")
			},

			None => {
				self.Dev.join("Program").join(Relative).with_extension("js")
			},
		};

		if let Some(Parent) = Dest.parent() {
			std::fs::create_dir_all(Parent).map_err(|Each| Each.to_string())?;
		}

		let Esbuild = self.Esbuild();

		let File_Text = File.to_string_lossy().to_string();

		let Dest_Text = Dest.to_string_lossy().to_string();

		let mut Command = Command::new(&Esbuild);

		if Text.starts_with("Polyfill/") {
			let Alias = format!(
				"--alias:@codeeditorland/wind={}",
				self.Land.join("Element/Wind").to_string_lossy()
			);

			Command.arg("--bundle").arg(Alias);
		}

		let Status = Command
			.arg(&File_Text)
			.arg("--target=esnext")
			.arg(format!("--outfile={Dest_Text}"))
			.status()
			.map_err(|Each| format!("esbuild: {Each}"))?;

		if !Status.success() {
			return Err(format!("esbuild failed for {Text}"));
		}

		// Recompile the workbench entries from source so the live payload
		// applies to a base without the previous payload markers.
		for Entry in [
			"vs/code/electron-browser/workbench/workbench.ts",
			"vs/code/browser/workbench/workbench.ts",
		] {
			let Source = self.Src().join(Entry);

			if Source.is_file() {
				self.Compile(&Source)?;

				let Module = Entry.trim_end_matches(".ts").to_string() + ".js";

				self.Realize_File(&Module)?;
			}
		}

		Ok(())
	}

	/// Re-run turbo's `prepublishOnly` for Sky and the changed package.
	async fn Package(&self, Name:&str) -> Result<(), String> {
		let Land = self.Land.clone();

		let Name = Name.to_string();

		tokio::task::spawn_blocking(move || {
			let Status = Command::new("pnpm")
				.current_dir(&Land)
				.args(["exec", "turbo", "run", "prepublishOnly"])
				.arg("--framework-inference=false")
				.arg("--filter=@codeeditorland/sky...")
				.arg(format!("--filter={Name}..."))
				.env("NODE_OPTIONS", "--max-old-space-size=16384")
				.status()
				.map_err(|Each| format!("turbo: {Each}"))?;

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

	/// Run the action for one changed owner.
	pub async fn Apply(&self, Kind:&Kind) -> Result<(), String> {
		match Kind {
			Kind::Vscode(File) => self.Vscode(File),

			Kind::Rewrite(File) => self.Rewrite(File),

			Kind::Package(Name) => self.Package(Name).await,

			Kind::Rust => self.Rust().await,
		}
	}
}
