//! # Bundle::Builder: the one bundle run
//!
//! ## Contract
//!
//! - `Struct`: the bundler state (`Config`, `ModuleGraph`, `Processed`).
//! - `Struct::Fn(Configuration::Bundle::Struct) -> Self`: creates a builder
//!   with the given options.
//! - `Struct::Add(&mut self, Entry::Struct)`: adds the entry's source when it
//!   is an entry point and not already listed.
//! - `Struct::Build(&mut self) -> anyhow::Result<Outcome::Struct>`: creates
//!   `OutputDir` and dispatches on `Config.Mode` (`SingleFile` -> `Single`,
//!   `Bundle`/`Watch` -> `Whole`, `Rolldown` -> `Fallback`).
//! - `Struct::Graph(&self) -> &HashMap<String, Vec<String>>`: the module graph
//!   collected so far.
//! - `Struct::Processed(&self) -> &[String]`: the files the build processed.
//! - `MUST` list only files actually written in the returned outcome.
//! - Refuses a missing `OutputDir` by creating it, and a Rolldown failure by
//!   returning an error from `Fallback` (mechanism: `anyhow::Result`).
//!
//! ## Limits
//!
//! - `Whole` produces no concatenated source map (`SourceMapPath` is `None`);
//!   per-module maps are written by `Single` and the Rolldown fallback.
//! - `Collect` extracts import specifiers by scanning lines, not by parsing.
//! - `Shake` drops comment and empty lines only; it is not a real tree shaker.
//! - `Mode::Watch` runs `Whole` once; this layer drives no watcher loop. The
//!   vendored `rolldown` crate exposes no watcher API (`rolldown_watcher` is a
//!   separate crate Rest does not depend on), and Rest's `CLI::Run::Watch` owns
//!   live watching.

use std::{
	collections::{HashMap, hash_map::DefaultHasher},
	hash::{Hash, Hasher},
	path::Path,
};

use crate::{
	Bundle::{Entry, Mode, Outcome, Rolldown},
	Compiler,
	Configuration,
};

/// Builds bundles from the configured entries.
pub struct Struct {
	/// The bundler options.
	Config:Configuration::Bundle::Struct,

	/// The module graph collected while the entries were read.
	ModuleGraph:HashMap<String, Vec<String>>,

	/// The files the build processed.
	Processed:Vec<String>,
}

impl Struct {
	/// Create a builder with the given options.
	pub fn Fn(Config:Configuration::Bundle::Struct) -> Self {
		Self { Config, ModuleGraph:HashMap::new(), Processed:Vec::new() }
	}

	/// Add an entry point.
	pub fn Add(&mut self, Entry:Entry::Struct) {
		match Entry.IsEntry && !self.Config.Entries.contains(&Entry.Source) {
			true => {
				self.Config.Entries.push(Entry.Source.clone());
			},

			false => {},
		}
	}

	/// Build the bundle according to the configured mode.
	pub fn Build(&mut self) -> anyhow::Result<Outcome::Struct> {
		std::fs::create_dir_all(&self.Config.OutputDir)?;

		match self.Config.Mode {
			Mode::Enum::SingleFile => self.Single(),

			Mode::Enum::Bundle => self.Whole(),

			Mode::Enum::Watch => self.Whole(),

			Mode::Enum::Rolldown => self.Fallback(),
		}
	}

	/// The module graph collected so far.
	pub fn Graph(&self) -> &HashMap<String, Vec<String>> { &self.ModuleGraph }

	/// The files the build processed.
	pub fn Processed(&self) -> &[String] { &self.Processed }

	/// Build each entry on its own.
	fn Single(&mut self) -> anyhow::Result<Outcome::Struct> {
		let mut Bundled = Vec::new();

		let mut Map:Option<String> = None;

		for Each in &self.Config.Entries {
			let Source = Path::new(Each);

			match Source.exists() {
				true => {},

				false => {
					continue;
				},
			}

			let Destination = self.Destination(Source);

			let Emitted = self.Compile(Source)?;

			Compiler::Write::Fn(&Destination, &Emitted.Code, &Emitted.Map)?;

			match &Emitted.Map {
				Some(_) => {
					match &Map {
						Some(_) => {},

						None => {
							Map =
								Some(format!("{}.map", Destination.display()));
						},
					}
				},

				None => {},
			}

			self.Processed.push(R!(Destination |> Lossy));

			Bundled.push(R!(Destination |> Lossy));
		}

		Ok(Outcome::Struct {
			BundledFiles:Bundled,

			Hash:self.Digest(),

			OutputPath:self.Config.OutputDir.clone(),

			SourceMapPath:Map,
		})
	}

	/// Concatenate every entry into one output file.
	fn Whole(&mut self) -> anyhow::Result<Outcome::Struct> {
		let mut Bundled = Vec::new();

		let mut All = String::new();

		let Paths:Vec<String> = self
			.Config
			.Entries
			.iter()
			.filter(|Each| Path::new(Each).exists())
			.cloned()
			.collect();

		for Each in Paths {
			let Source = Path::new(&Each);

			self.Collect(Source)?;

			All.push_str(&self.Compile(Source)?.Code);

			All.push('\n');

			self.Processed.push(Each.clone());

			Bundled.push(Each);
		}

		match self.Config.TreeShaking {
			true => {
				All = self.Shake(All);
			},

			false => {},
		}

		let Name = self.Name();

		let Destination = Path::new(&self.Config.OutputDir).join(&Name);

		Write!(&Destination, &All);

		// `Whole` concatenates compiled modules into one file; a concatenated
		// map (with every source offset by the preceding modules) is not
		// produced here, so none is claimed. Per-module maps are written by
		// `Single` (through `Compiler::Write`) and by the Rolldown fallback.
		Ok(Outcome::Struct {
			BundledFiles:Bundled,

			Hash:self.Digest(),

			OutputPath:R!(Destination |> Lossy),

			SourceMapPath:None,
		})
	}

	/// Build through the explicitly selected Rolldown fallback.
	fn Fallback(&mut self) -> anyhow::Result<Outcome::Struct> {
		Rolldown::Struct::Fn().Build(&self.Config)
	}

	/// The output path one entry is compiled for: its own name under the output
	/// directory, with a TypeScript suffix mapped to `.js`.
	fn Destination(&self, Source:&Path) -> std::path::PathBuf {
		let Name = Source
			.file_name()
			.and_then(|Each| Each.to_str())
			.unwrap_or("output.js")
			.replace(".ts", ".js");

		Path::new(&self.Config.OutputDir).join(Name)
	}

	/// Compile one entry through `Compiler`, with the bundle's options.
	fn Compile(&self, Source:&Path) -> anyhow::Result<Compiler::Emit::Struct> {
		let Text = Read!(Source);

		let Config = self.Config.Compiler();

		let Parser = Configuration::Parse::Struct::Fn(&Config);

		let Options = Configuration::Transform::Struct::Fn(&Config);

		let Generator = Configuration::Generate::Struct::Fn(&Config);

		let Destination = self.Destination(Source);

		let Generated = Compiler::Parse::Compile(
			&Text,
			&Source.to_string_lossy(),
			&Parser,
			&Options,
			&Destination,
			&Generator,
		)?;

		Ok(Compiler::Emit::Fn(Generated.Code, Generated.Map, &Destination))
	}

	/// Collect the imports one entry names.
	fn Collect(&mut self, Source:&Path) -> anyhow::Result<()> {
		let Text = Read!(Source);

		let mut Dependencies = Vec::new();

		for Line in Text.lines() {
			let Trimmed = Line.trim();

			match Trimmed.starts_with("import ") {
				true => {
					match Trimmed.find("from") {
						Some(At) => {
							let Rest = &Trimmed[At + 4..];

							match Rest.find('"') {
								Some(Open) => {
									match Rest[Open + 1..].find('"') {
										Some(Close) => {
											Dependencies.push(
												Rest[Open + 1
													..Open + 1 + Close]
													.to_string(),
											);
										},

										None => {},
									}
								},

								None => {},
							}
						},

						None => {},
					}
				},

				false => {},
			}
		}

		self.ModuleGraph.insert(R!(Source |> Lossy), Dependencies);

		Ok(())
	}

	/// Drop comments and empty lines from a concatenated bundle.
	fn Shake(&self, Content:String) -> String {
		let mut Result = String::new();

		for Line in Content.lines() {
			let Trimmed = Line.trim();

			match Trimmed.is_empty() || Trimmed.starts_with("//") {
				true => {},

				false => {
					Result.push_str(Line);

					Result.push('\n');
				},
			}
		}

		Result
	}

	/// The output file name, with `{name}` filled from the first entry.
	fn Name(&self) -> String {
		let Name = self
			.Config
			.Entries
			.first()
			.and_then(|Each| Path::new(Each).file_stem())
			.and_then(|Each| Each.to_str())
			.unwrap_or("bundle");

		self.Config.OutputFile.replace("{name}", Name)
	}

	/// A digest of the entry list, for cache invalidation.
	fn Digest(&self) -> String {
		let mut Hasher = DefaultHasher::new();

		for Each in &self.Config.Entries {
			Each.hash(&mut Hasher);
		}

		format!("{:x}", Hasher.finish())
	}
}
