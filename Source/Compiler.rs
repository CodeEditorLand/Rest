//! # Compiler: one file from source text to JavaScript
//!
//! ## What this is
//!
//! The OXC compiler itself: the typed options, the running totals, and the
//! one method that takes a file's text to its output path through parse,
//! transform and generate.
//!
//! ## Why it exists
//!
//! The three stages share an allocator. Keeping them in one method means
//! the allocator and the AST it owns are dropped together at the end of one
//! block, before the next file is parsed, which is the invariant the
//! original segfault broke. One parse per revision is also the plan's
//! requirement, and it can only be stated where all three stages meet.
//!
//! ## What it refuses
//!
//! - A second parse: one call parses, transforms and generates, so the AST is
//!   never re-parsed and never outlives its allocator.
//! - A dangling AST: `Parse::Compile` owns the allocator for the whole
//!   sequence, so there is no lifetime to extend and no `unsafe` in the path.
//! - A silent stage failure: a parse, transform or codegen error becomes an
//!   `anyhow` error naming the stage.

use std::{
	path::Path,
	sync::{Arc, Mutex},
	time::Instant,
};

use crate::Configuration;

pub mod Generate;

pub mod Metric;

pub mod Parse;

pub mod Run;

pub mod Transform;

pub mod Watch;

/// The OXC compiler: options, totals, and the compile run.
pub struct Struct {
	/// The typed options every file is compiled under.
	pub Config:Configuration::Compiler::Struct,

	/// The running totals a build reports.
	pub Metric:Arc<Mutex<Metric::Struct>>,
}

impl Struct {
	/// Create a compiler with the given options.
	pub fn Fn(Config:Configuration::Compiler::Struct) -> Self {
		Self { Config, Metric:Arc::new(Mutex::new(Metric::Struct::default())) }
	}

	/// Compile one source text into the given output path.
	///
	/// The parse, the transform and the code generation happen in one
	/// block so the allocator and the AST are dropped together before the
	/// next file is read.
	pub fn Compile(
		&self,

		FilePath:&str,

		Input:String,

		Output:&Path,

		/// How many directories below the output root this file sits. The
		/// rewritten helper specifiers are relative to it.
		Depth:usize,

		UseDefineForClassFields:bool,
	) -> anyhow::Result<String> {
		let Begin = Instant::now();

		let Code = {
			let Parser = Configuration::Parse::Struct::Fn(&self.Config);

			let mut Options =
				Configuration::Transform::Struct::Fn(&self.Config);

			Options.UseDefineForClassFields = UseDefineForClassFields;

			let Generator = Configuration::Generate::Struct::Fn(&self.Config);

			// Parse, transform and generate in one scope. The AST never
			// outlives the allocator it borrows, so no lifetime has to be
			// extended and no `unsafe` is needed to say so.
			let Generated = Parse::Compile(
				&Input, FilePath, &Parser, &Options, Output, &Generator,
			)?;

			let Code = match &Generated.Map {
				// The comment is what makes the map discoverable at runtime;
				// a map file nobody references is dead weight.
				Some(_) => {
					format!(
						"{}\n//# sourceMappingURL={}.map\n",
						Generated.Code,
						Output
							.file_name()
							.map(|Each| Each.to_string_lossy().to_string())
							.unwrap_or_default()
					)
				},

				None => Generated.Code,
			};

			// The emitter imports its runtime helpers from a package nobody
			// provides - `@oxc-project/runtime`, absent from every
			// `node_modules` here. They are written beside the output instead,
			// so each specifier is rewritten to the relative path that reaches
			// them.
			//
			// Longest name first: `decorate` is a prefix of `decorateParam`,
			// so replacing it first would corrupt the longer specifier into
			// `.../decorate.jsParam`.
			let mut Code = Code;

			for Name in ["decorateMetadata", "decorateParam", "decorate", "usingCtx"] {
				Code = Code.replace(
					&crate::Helper::Emitted(Name),

					&crate::Helper::Specifier(Depth, Name),
				);
			}

			(Code, Generated.Map)
		};

		match Output.parent() {
			Some(Parent) => {
				std::fs::create_dir_all(Parent)?;
			},

			None => {},
		}

		let (Code, Map) = Code;

		std::fs::write(Output, &Code)?;

		// The map is written beside the code under the same base name, which is
		// what the `sourceMappingURL` comment in the code points at.
		match Map {
			Some(Map) => {
				std::fs::write(
					std::path::PathBuf::from(format!(
						"{}.map",
						Output.display()
					)),
					Map,
				)?;
			},

			None => {},
		}

		{
			let mut Totals = self.Metric.lock().unwrap();

			Totals.Count += 1;

			Totals.Elapsed += Begin.elapsed();
		}

		Ok(Output.to_string_lossy().to_string())
	}
}
