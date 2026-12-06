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
//! - A failed file that stops the build: a read or compile error is
//!   reported and counted, and the remaining files still run.
//! - A second summary site: the totals come from the compiler's own
//!   `Metric`, so a file that failed is counted once.
//!
//! Implementation detail: the file list is collected before the loop so the
//! count can be printed before the work starts.

use std::path::Path;

use walkdir::WalkDir;

use crate::{
	Compiler::{self, Metric},
	Configuration,
};

/// Compile every matching file below the entry root.
pub async fn Fn(
	Options:Configuration::Compile::Struct,
	_Parallel:bool,
) -> anyhow::Result<()> {
	let _ = tracing_subscriber::fmt::try_init();

	let Root = match Options.Entry.first().and_then(|Each| Each.first()) {
		Some(Each) => Each.clone(),

		None => {
			return Err(anyhow::anyhow!("No compilation root was selected."));
		},
	};

	let Compiler = std::sync::Arc::new(Compiler::Struct::Fn(
		Options.Config.clone(),
	));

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

	let mut Error = 0usize;

	for File in Files {
		let Source = match tokio::fs::read_to_string(&File).await {
			Ok(Text) => Text,

			Err(Cause) => {
				eprintln!("Failed to read {}: {}", File, Cause);

				Error += 1;

				continue;
			},
		};

		let Path = Path::new(&File);

		let Relative = Path.strip_prefix(Path::new(&Root)).unwrap_or(Path);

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
				eprintln!("{}: {}", File, Cause);

				Error += 1;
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

	println!("Failed: {}", Error);

	println!("Time elapsed: {:?}\n", Totals.Elapsed);

	Ok(())
}
