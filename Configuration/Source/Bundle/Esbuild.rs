//! # Bundle::Esbuild: the explicitly selected fallback
//!
//! ## Contract
//!
//! - `Struct`: a wrapper around the esbuild command line, with an optional
//!   explicit binary path.
//! - `Struct::Fn() -> Self`: a wrapper with no explicit binary.
//! - `Struct::With(self, impl Into<String>) -> Self`: names the esbuild binary
//!   explicitly.
//! - `Struct::Available(&self) -> bool`: whether `Find` locates a binary.
//! - `Struct::Build(&self, &Configuration::Bundle::Struct) ->
//!   anyhow::Result<Outcome::Struct>`: assembles the esbuild arguments
//!   (entries, `--outdir`, format, target, source maps, minification, tree
//!   shaking, watch, externals, `--platform=browser`), runs esbuild, and
//!   returns the outcome.
//! - Refuses a missing esbuild with an error naming the install command, and a
//!   non-zero esbuild exit with its stderr (mechanism: `anyhow::Result`).
//!
//! ## Limits
//!
//! - It finds a binary but never installs one; provisioning is `SideCar`'s job.
//! - `Find` checks an explicit path, four `node_modules` locations, then
//!   `esbuild --version` on `PATH`.
//! - The returned `Hash` is empty and the reported map path is derived from
//!   `OutputDir`, not from esbuild's actual output.

use std::{path::Path, process::Command};

use crate::{Bundle::Outcome, Configuration};

/// A wrapper around the esbuild command line.
pub struct Struct {

	/// The esbuild binary, when one was named explicitly.
	Path:Option<String>,
}

impl Struct {

	/// A wrapper with no explicit binary.
	pub fn Fn() -> Self { Self { Path:None } }

	/// Name the esbuild binary explicitly.
	pub fn With(mut self, Path:impl Into<String>) -> Self {
		self.Path = Some(Path.into());

		self
	}

	/// Whether esbuild can be found.
	pub fn Available(&self) -> bool { self.Find().is_some() }

	/// Build through esbuild with the given options.
	pub fn Build(
		&self,

		Config:&Configuration::Bundle::Struct,
	) -> anyhow::Result<Outcome::Struct> {
		let Binary = self.Find().ok_or_else(|| {
			anyhow::anyhow!(
				"esbuild not found. Install it with: npm install esbuild"
			)
		})?;

		let mut Arguments = Vec::new();

		for Each in &Config.Entries {
			Arguments.push("--bundle".to_string());

			Arguments.push(Each.clone());
		}

		Arguments.push("--outdir".to_string());

		Arguments.push(Config.OutputDir.clone());

		Arguments.push("--format".to_string());

		Arguments.push(Config.Format.clone());

		Arguments.push("--target".to_string());

		Arguments.push(Config.Target.clone());

		match Config.SourceMap {
			true => {
				Arguments.push("--sourcemap".to_string());
			},

			false => {},
		}

		match Config.InlineSourceMap {
			true => {
				Arguments.push("--sourcemap=inline".to_string());
			},

			false => {},
		}

		match Config.Minify {
			true => {
				Arguments.push("--minify".to_string());
			},

			false => {},
		}

		match Config.TreeShaking {
			true => {},

			false => {
				Arguments.push("--tree-shaking=false".to_string());
			},
		}

		match Config.Watch {
			true => {
				Arguments.push("--watch".to_string());
			},

			false => {},
		}

		for Each in &Config.Externals {
			Arguments.push("--external".to_string());

			Arguments.push(Each.clone());
		}

		Arguments.push("--platform=browser".to_string());

		let Output = Command::new(&Binary).args(&Arguments).output().map_err(
			|Cause| anyhow::anyhow!("Failed to run esbuild: {}", Cause),
		)?;

		match Output.status.success() {
			true => {},

			false => {
				return Err(anyhow::anyhow!(
					"esbuild failed: {}",

					String::from_utf8_lossy(&Output.stderr)
				));
			},
		}

		let mut Bundled = Vec::new();

		for Each in &Config.Entries {
			let Name = Path::new(Each)
				.file_stem()
				.and_then(|Each| Each.to_str())
				.unwrap_or("output");

			let Extension = match Config.Format.as_str() {
				"cjs" => "cjs",

				_ => "js",
			};

			Bundled
				.push(format!("{}/{}.{}", Config.OutputDir, Name, Extension));
		}

		Ok(Outcome::Struct {
			BundledFiles:Bundled,

			Hash:String::new(),

			OutputPath:Config.OutputDir.clone(),

			SourceMapPath:match Config.SourceMap {
				true => Some(format!("{}.map", Config.OutputDir)),

				false => None,
			},
		})
	}

	/// Locate the esbuild binary.
	fn Find(&self) -> Option<String> {
		match &self.Path {
			Some(Path) => {
				match Path::new(Path).exists() {
					true => {
						return Some(Path.clone());
					},

					false => {},
				}
			},

			None => {},
		}

		let Candidates = [
			"./node_modules/.bin/esbuild",

			"./node_modules/esbuild/bin/esbuild",

			"../node_modules/.bin/esbuild",

			"../../node_modules/.bin/esbuild",
		];

		for Each in Candidates {
			match Path::new(Each).exists() {
				true => {
					return Some(Each.to_string());
				},

				false => {},
			}
		}

		match Command::new("esbuild").arg("--version").output().is_ok() {
			true => Some("esbuild".to_string()),

			false => None,
		}
	}
}
