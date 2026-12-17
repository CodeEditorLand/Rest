//! # Compiler::Run::Walk: the files one build processes
//!
//! ## What this is
//!
//! Every configured root is walked for files carrying the pattern, each file
//! keeps the root it was found under so its destination stays relative to that
//! root, and the per-root lists are merged in root order with global
//! de-duplication.
//!
//! ## Why it exists
//!
//! Selecting only the first root silently compiled a fraction of the tree, and
//! a nested root would otherwise compile the same file twice. The walk is one
//! function so both facts hold in one place.
//!
//! ## What it refuses
//!
//! - A declaration file: `.d.ts` files describe types and produce no
//!   JavaScript, so they are skipped.
//! - An undeclared exclusion: `--Exclude` was on the verb's surface and read
//!   nowhere once, so every build compiled the whole test corpus; the fragment
//!   list is applied here, the same rule the default walk uses.
//! - A walk order that depends on timing: the merge keeps root order and the
//!   order a sequential walk produced.

use rayon::prelude::*;
use walkdir::WalkDir;

/// Collect the files the compile will process: `(path, root)` pairs in root
/// order, de-duplicated across nested roots.
pub fn Fn(
	Roots:&[String],

	Exclude:&[String],

	Pattern:&str,
) -> Vec<(String, String)> {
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
				if Exclude.iter().any(|Each| {
					!Each.is_empty() && Text.contains(Each.as_str())
				}) {
					continue;
				}

				if !Path.is_file()
					|| !Text.ends_with(Pattern)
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

	Files
}
