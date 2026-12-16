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
//! - An ignored concurrency request: `Parallel` selects the driver, so a caller
//!   that asks for concurrency gets it or gets the sequential path by naming
//!   it.
//! - An order that depends on timing: concurrent work reports in file order, so
//!   two runs of the same tree print the same diagnostics in the same sequence.
//!
//! Implementation detail: the file list is collected before the loop so the
//! count can be printed before the work starts.

pub mod Diagnostic;

pub mod Failure;

use std::{path::Path, sync::Arc};

use rayon::prelude::*;
use walkdir::WalkDir;

use crate::{
	Compiler::{self, Metric},
	Configuration,
};

/// Compile one file, returning what failed rather than reporting it.
///
/// ## Why it exists
///
/// Both drivers call this, so the sequential path and the concurrent path
/// cannot disagree about the destination mapping or the skip rules.
fn One(
	Compiler:&Compiler::Struct,

	File:&str,

	Root:&str,

	Output:&str,

	UseDefineForClassFields:bool,
) -> Result<(), Diagnostic::Struct> {
	let Path = Path::new(File);

	// A watched rebuild names one file as its root, and stripping that
	// file leaves nothing: the file keeps its own name under the output
	// directory rather than collapsing to the directory itself.
	let Relative = match Path.strip_prefix(Path::new(Root)) {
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

	let Destination = Path::new(Output).join(Relative).with_extension("js");

	let Source = match std::fs::read_to_string(Path) {
		Ok(Text) => Text,

		Err(Cause) => {
			return Err(Diagnostic::Struct {
				File:File.to_string(),

				Cause:Cause.to_string(),

				Read:true,
			});
		},
	};

	Compiler
		.Compile(File, Source, &Destination, UseDefineForClassFields)
		.map(|_| ())
		.map_err(|Cause| {
			Diagnostic::Struct {
				File:File.to_string(),

				Cause:Cause.to_string(),

				Read:false,
			}
		})
}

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
/// - Concurrency that outruns the machine: the worker count is the available
///   parallelism, capped, so a wide tree cannot open thousands of blocking
///   threads.
pub async fn Attempt<Report:FnMut(Diagnostic::Struct) + Send>(
	Options:Configuration::Compile::Struct,

	Parallel:bool,

	mut Report:Report,
) -> Result<(), Failure::Enum> {
	let _ = tracing_subscriber::fmt::try_init();

	#[cfg(feature = "REPL")]
	let Telemetry_Start = REPL::Telemetry::Timestamp();

	// The wall clock for the whole call. A single `Time elapsed` varied 7x
	// between runs of identical input, and the per-file sum cannot explain
	// it, so each phase reports its own span and the remainder is visible
	// as the difference rather than guessed at.
	let Started = std::time::Instant::now();

	let Roots:Vec<String> = Options.Entry.iter().flatten().cloned().collect();

	if Roots.is_empty() {
		return Err(Failure::Enum::Pipeline(anyhow::anyhow!(
			"No compilation root was selected."
		)));
	}

	let Compiler = Arc::new(Compiler::Struct::Fn(Options.Config.clone()));

	let Output = Options.Output.clone();

	let Pattern = Options.Pattern.clone();

	let UseDefineForClassFields = Options.UseDefineForClassFields;

	println!("Compiling {} to {}", Roots.join(", "), Output);

	// Every configured root is walked, and each file keeps the root it was
	// found under so its destination stays relative to that root. Selecting
	// only the first root silently compiled a fraction of the tree.
	let WalkStarted = std::time::Instant::now();

	// Every configured root is its own walk, so the roots are walked on
	// rayon's pool and their file lists are merged in root order. The merge
	// keeps the global de-duplication and the order a sequential walk
	// produced.
	let PerRoot:Vec<Vec<(String, String)>> = Roots
		.par_iter()
		.map(|Root:&String| -> Vec<(String, String)> {
			let mut Local:Vec<(String, String)> = Vec::new();

			let mut Seen:std::collections::HashSet<String> =
				std::collections::HashSet::new();

			for Each in WalkDir::new(Root).follow_links(true) {
				let Entry = match Each {
					Ok(Each) => Each,

					Err(_) => continue,
				};

				let Path = Entry.path();

				let Text = Path.to_string_lossy();

				// The declared exclusions, applied where the files are
				// chosen. Substring match on the full path, the same rule
				// the default walk uses - `--Exclude` was on this verb's
				// surface and read nowhere, so every build compiled the
				// whole test corpus.
				if Options.Exclude.iter().any(|Each| {
					!Each.is_empty() && Text.contains(Each.as_str())
				}) {
					continue;
				}

				if !Path.is_file()
					|| !Text.ends_with(&Pattern)
					|| Text.ends_with(".d.ts")
				{
					continue;
				}

				// A nested root would otherwise compile the same file twice.
				if Seen.insert(Text.to_string()) {
					Local.push((Text.to_string(), Root.clone()));
				}
			}

			Local
		})
		.collect();

	let mut Files:Vec<(String, String)> = Vec::new();

	let mut Seen:std::collections::HashSet<String> =
		std::collections::HashSet::new();

	for Local in PerRoot {
		for (Text, Root) in Local {
			// A nested root would otherwise compile the same file twice.
			if Seen.insert(Text.clone()) {
				Files.push((Text, Root));
			}
		}
	}

	let Walked = WalkStarted.elapsed();

	#[cfg(feature = "REPL")]
	let FileCount = Files.len();

	println!("Found {} files in {}", Files.len(), Roots.join(", "));

	let Workers = match Parallel {
		true => {
			std::thread::available_parallelism()
				.map(|Each| Each.get())
				.unwrap_or(4)
				.min(16)
		},

		false => 1,
	};

	let mut Count = 0usize;

	let mut Failed:Vec<Diagnostic::Struct> = Vec::new();

	let CompileStarted = std::time::Instant::now();

	match Workers > 1 {
		false => {
			for (File, Root) in Files {
				match One(
					&Compiler,
					&File,
					&Root,
					&Output,
					UseDefineForClassFields,
				) {
					Ok(()) => {
						Count += 1;
					},

					Err(Each) => {
						Report(Each.clone());

						Failed.push(Each);
					},
				}
			}
		},

		true => {
			use futures::StreamExt;

			let mut Results:Vec<(usize, Result<(), Diagnostic::Struct>)> =
				futures::stream::iter(Files.into_iter().enumerate())
					.map(|(Index, (File, Root))| {
						let Compiler = Arc::clone(&Compiler);

						let Output = Output.clone();

						async move {
							let Outcome =
								tokio::task::spawn_blocking(move || {
									One(
										&Compiler,
										&File,
										&Root,
										&Output,
										UseDefineForClassFields,
									)
								})
								.await
								.unwrap_or_else(|Cause| {
									Err(Diagnostic::Struct {
										File:"<worker>".to_string(),

										Cause:Cause.to_string(),

										Read:true,
									})
								});

							(Index, Outcome)
						}
					})
					.buffer_unordered(Workers)
					.collect()
					.await;

			// Concurrent work finishes in any order; the report does not.
			Results.sort_by_key(|(Index, _)| *Index);

			for (_, Outcome) in Results {
				match Outcome {
					Ok(()) => {
						Count += 1;
					},

					Err(Each) => {
						Report(Each.clone());

						Failed.push(Each);
					},
				}
			}
		},
	}

	let Compiled = CompileStarted.elapsed();

	let Totals:Metric::Struct = {
		let Outlook = Compiler.Metric.lock().unwrap();

		Metric::Struct {
			Count:Outlook.Count,

			Elapsed:Outlook.Elapsed,

			Waiting:Outlook.Waiting,

			Error:Outlook.Error,
		}
	};

	println!("\n=== Compilation Summary ===");

	println!("Total files processed: {}", Totals.Count);

	println!("Successful: {}", Count);

	println!("Failed: {}", Failed.len());

	println!("Time elapsed: {:?}\n", Totals.Elapsed);

	// Reported raw, not as a decomposition: under `Parallel` the per-file
	// sum counts every worker's span at once, so it can exceed the wall
	// clock. What the four numbers separate is which phase moved - a walk
	// that grew is a tree or a filesystem, a compile that grew is parsing,
	// and a wall clock that grew while both held still is contention.
	println!("Walk: {:?}", Walked);

	println!("Compile: {:?}", Compiled);

	println!("Per-file sum: {:?}", Totals.Elapsed);

	println!("Lock wait: {:?}", Totals.Waiting);

	println!("Wall: {:?}\n", Started.elapsed());

	#[cfg(feature = "REPL")]
	{
		let FailedCount = Failed.len();

		let FilesAttr = FileCount.to_string();

		let FailedAttr = FailedCount.to_string();

		let ErrorText = match FailedCount {
			0 => None,

			_ => Some(format!("{} file(s) failed", FailedCount)),
		};

		let Summary = match ErrorText.as_deref() {
			Some(Why) => format!("rest.compile {} files, {}", FileCount, Why),

			None => format!("rest.compile {} files, 0 failed", FileCount),
		};

		REPL::Telemetry::Span(
			"rest.compile",
			"rest",
			Telemetry_Start,
			REPL::Telemetry::Timestamp(),
			&[
				("rest.files", FilesAttr.as_str()),
				("rest.failed", FailedAttr.as_str()),
				(
					"rest.parallel",
					match Parallel {
						true => "true",

						false => "false",
					},
				),
			],
			ErrorText.as_deref(),
		);

		REPL::Telemetry::Log(
			&Summary,
			"rest",
			match FailedCount {
				0 => "info",

				_ => "error",
			},
			&[
				("rest.files", FilesAttr.as_str()),
				("rest.failed", FailedAttr.as_str()),
			],
		);
	}

	match Failed.is_empty() {
		true => Ok(()),

		false => Err(Failure::Enum::Diagnostic(Failed)),
	}
}

/// Compile every matching file below the entry root.
///
/// ## What it refuses
///
/// A build that reports failed files as a success: the exit code of a build
/// verb is the answer to "did this tree compile", and a caller that cannot
/// trust it will publish artifacts that were never produced.
pub async fn Fn(
	Options:Configuration::Compile::Struct,

	Parallel:bool,
) -> anyhow::Result<()> {
	match Attempt(Options, Parallel, |Each| eprintln!("{}", Each)).await {
		Ok(()) => Ok(()),

		// A file that did not compile has already been reported and counted.
		// The run is still a failure: a build that emits nothing for a source
		// file must not exit zero, or the caller publishes a target that does
		// not contain what it claims.
		Err(Failure::Enum::Diagnostic(All)) => {
			Err(anyhow::anyhow!("{} file(s) failed to build", All.len()))
		},

		Err(Failure::Enum::Pipeline(Cause)) => Err(Cause),
	}
}
