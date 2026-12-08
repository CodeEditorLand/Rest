//! # Compiler::Run: one build over a selected root
//!
//! ## What this is
//!
//! The `compile` verb's work: walk the selected root for files carrying the
//! pattern, compile each one into the output directory at the same relative
//! path, and print the totals.
//!
//! ## Why it exists
//!
//! The walk, the destination mapping and the summary are one run. Putting
//! them here means a one-shot build and a watched rebuild produce the same
//! output path for the same input, because both call this function.
//!
//! ## What it refuses
//!
//! - A declaration file: `.d.ts` files describe types and produce no
//!   JavaScript, so they are skipped.
//! - A failed file that stops the build: a read or compile error is reported
//!   and counted, and the remaining files still run.
//! - A second summary site: the totals come from the compiler's own `Metric`,
//!   so a file that failed is counted once.
//! - A failure that does not say what kind it is: every failure is either a
//!   `Diagnostic` about one file or the `Pipeline` being unable to run, so a
//!   caller can tell the answer a user is waiting for from its own malfunction.
//!
//! Implementation detail: the file list is collected before the loop so the
//! count can be printed before the work starts.

use std::path::Path;

use walkdir::WalkDir;

use crate::{
	Compiler::{self, Metric},
	Configuration,
};

/// One file that did not build.
///
/// ## Why it exists
///
/// A failed file is data, not a malfunction: the user asked what their source
/// compiles to and this is the answer. Carrying the file and the cause in one
/// value lets a caller report it without re-deriving either.
#[derive(Clone, Debug)]
pub struct Diagnostic {
	/// The file that failed.
	pub File:String,

	/// Why it failed.
	pub Cause:String,

	/// Whether the file could not be read, rather than not compiled.
	pub Read:bool,
}

impl std::fmt::Display for Diagnostic {
	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self.Read {
			true => {
				write!(
					Formatter,
					"Failed to read {}: {}",
					self.File, self.Cause
				)
			},

			false => {
				write!(Formatter, "{}: {}", self.File, self.Cause)
			},
		}
	}
}

/// Why a build produced no output for at least one file.
///
/// ## Why it exists
///
/// A watch loop must tell two failures apart. A file that does not compile is
/// the answer the user is waiting for, so the loop reports it and keeps
/// listening. A build that cannot run at all is the loop's own malfunction, and
/// repeating it on every write helps nobody. One type carries both so a caller
/// cannot discard the distinction by ignoring an `anyhow::Error`.
#[derive(Debug)]
pub enum Failure {
	/// Files did not build, one diagnostic each; the run continued.
	Diagnostic(Vec<Diagnostic>),

	/// The build could not run: there was no root, so nothing was attempted.
	Pipeline(anyhow::Error),
}

impl std::fmt::Display for Failure {
	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Failure::Diagnostic(All) => {
				write!(Formatter, "{} file(s) failed to build", All.len())
			},

			Failure::Pipeline(Cause) => {
				write!(Formatter, "{}", Cause)
			},
		}
	}
}

impl std::error::Error for Failure {}

/// Compile every matching file below the entry root, handing each failed file
/// to `Report` as it happens.
///
/// ## Why it exists
///
/// The caller decides where a diagnostic goes: the `compile` verb prints it,
/// the watcher reports it through its own channel. Splitting the walk from the
/// report means both see the same failure in the same order.
///
/// ## What it refuses
///
/// - A build with no root: nothing can be walked, so that is a `Pipeline`
///   failure rather than an empty success.
/// - A first failure that stops the rest: every file is attempted, and all
///   diagnostics come back together.
pub async fn Attempt<Report:FnMut(Diagnostic)>(
	Options:Configuration::Compile::Struct,

	_Parallel:bool,

	mut Report:Report,
) -> Result<(), Failure> {
	let _ = tracing_subscriber::fmt::try_init();

	let Root = match Options.Entry.first().and_then(|Each| Each.first()) {
		Some(Each) => Each.clone(),

		None => {
			return Err(Failure::Pipeline(anyhow::anyhow!(
				"No compilation root was selected."
			)));
		},
	};

	let Compiler =
		std::sync::Arc::new(Compiler::Struct::Fn(Options.Config.clone()));

	let Output = Options.Output.clone();

	let Pattern = Options.Pattern.clone();

	println!("Compiling {} to {}", Root, Output);

	let Files:Vec<String> = WalkDir::new(&Root)
		.follow_links(true)
		.into_iter()
		.filter_map(|Each| {
			let Entry = Each.ok()?;

			let Path = Entry.path();

			let Text = Path.to_string_lossy();

			match Path.is_file()
				&& Text.ends_with(&Pattern)
				&& !Text.ends_with(".d.ts")
			{
				true => Some(Text.to_string()),

				false => None,
			}
		})
		.collect();

	println!("Found {} files in {}", Files.len(), Root);

	let mut Count = 0usize;

	let mut Failed:Vec<Diagnostic> = Vec::new();

	for File in Files {
		let Source = match tokio::fs::read_to_string(&File).await {
			Ok(Text) => Text,

			Err(Cause) => {
				let Each = Diagnostic {
					File:File.clone(),

					Cause:Cause.to_string(),

					Read:true,
				};

				Report(Each.clone());

				Failed.push(Each);

				continue;
			},
		};

		let Path = Path::new(&File);

		// A watched rebuild names one file as its root, and stripping that
		// file leaves nothing: the file keeps its own name under the output
		// directory rather than collapsing to the directory itself.
		let Relative = match Path.strip_prefix(Path::new(&Root)) {
			Ok(Each) => {
				match Each.as_os_str().is_empty() {
					true => {
						match Path.file_name() {
							Some(Name) => Path::new(Name),

							None => Path,
						}
					},

					false => Each,
				}
			},

			Err(_) => Path,
		};

		let Destination =
			Path::new(&Output).join(Relative).with_extension("js");

		match Compiler.Compile(
			&File,
			Source,
			&Destination,
			Options.UseDefineForClassFields,
		) {
			Ok(_) => {
				Count += 1;
			},

			Err(Cause) => {
				let Each = Diagnostic {
					File:File.clone(),

					Cause:Cause.to_string(),

					Read:false,
				};

				Report(Each.clone());

				Failed.push(Each);
			},
		}
	}

	let Totals:Metric::Struct = {
		let Outlook = Compiler.Metric.lock().unwrap();

		Metric::Struct {
			Count:Outlook.Count,

			Elapsed:Outlook.Elapsed,

			Error:Outlook.Error,
		}
	};

	println!("\n=== Compilation Summary ===");

	println!("Total files processed: {}", Totals.Count);

	println!("Successful: {}", Count);

	println!("Failed: {}", Failed.len());

	println!("Time elapsed: {:?}\n", Totals.Elapsed);

	match Failed.is_empty() {
		true => Ok(()),

		false => Err(Failure::Diagnostic(Failed)),
	}
}

/// Compile every matching file below the entry root.
pub async fn Fn(
	Options:Configuration::Compile::Struct,

	Parallel:bool,
) -> anyhow::Result<()> {
	match Attempt(Options, Parallel, |Each| eprintln!("{}", Each)).await {
		Ok(()) => Ok(()),

		// A file that did not compile has already been reported and counted:
		// the verb's exit code is about the run, not about the sources.
		Err(Failure::Diagnostic(_)) => Ok(()),

		Err(Failure::Pipeline(Cause)) => Err(Cause),
	}
}
