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
//! - A second parse: the AST is borrowed from `Parse::Fn` through transform and
//!   codegen, never re-parsed.
//! - A dangling AST: the program is borrowed from `Parsed`, which owns both the
//!   program and the allocator, so the AST never outlives its memory.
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

pub mod Parsed;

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

		UseDefineForClassFields:bool,
	) -> anyhow::Result<String> {
		let Begin = Instant::now();

		let Code = {
			let Parser = Configuration::Parse::Struct::Fn(&self.Config);

			let mut Parsed =
				Parse::Fn(&Input, FilePath, &Parser).map_err(|Errors| {
					anyhow::anyhow!("Parse errors: {:?}", Errors)
				})?;

			let mut Options =
				Configuration::Transform::Struct::Fn(&self.Config);

			Options.UseDefineForClassFields = UseDefineForClassFields;

			// SAFETY: `Parsed` owns both the program and the allocator, and
			// it stays in scope for this whole block. The AST is borrowed,
			// never moved out, so it cannot outlive the memory it points to.
			let Program = unsafe {
				std::mem::transmute::<
					&mut oxc_ast::ast::Program<'static>,
					&mut oxc_ast::ast::Program<'_>,
				>(&mut Parsed.Program)
			};

			let SourceType = oxc_span::SourceType::from_path(FilePath)
				.unwrap_or(oxc_span::SourceType::ts());

			Transform::Fn(
				&Parsed.Allocator,
				Program,
				FilePath,
				SourceType,
				&Options,
			)
			.map_err(|Errors| {
				anyhow::anyhow!("Transform errors: {:?}", Errors)
			})?;

			let Generator = Configuration::Generate::Struct::Fn(&self.Config);

			let Generated = Generate::Fn(
				&Parsed.Allocator,
				Program,
				SourceType,
				Output,
				&Generator,
			)
			.map_err(|Cause| anyhow::anyhow!("Codegen error: {}", Cause))?;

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
		if let Some(Map) = Map {
			std::fs::write(
				std::path::PathBuf::from(format!("{}.map", Output.display())),
				Map,
			)?;
		}

		{
			let mut Totals = self.Metric.lock().unwrap();

			Totals.Count += 1;

			Totals.Elapsed += Begin.elapsed();
		}

		Ok(Output.to_string_lossy().to_string())
	}
}
