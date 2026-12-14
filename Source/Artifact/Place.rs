//! # Artifact::Place: realise a declared candidate set from a config file
//!
//! ## What this is
//!
//! Reads a JSON list of candidate objects and hands each one to
//! `Artifact::Fn`, printing what it realised.
//!
//! ## Why it exists
//!
//! `Artifact::Fn` could copy a tree, but nothing could ask it to: the placement
//! existed as a mechanism with no verb, so the build script copied with the
//! shell instead. A verb is the difference between a declared step and a
//! command that only works on the machine it was typed on. The tree-copy half
//! of a build - built-in extensions beside the compiler output, a product
//! descriptor at the root - belongs here, not in a `cp`.
//!
//! ## What it refuses
//!
//! - An empty candidate list: a config with nothing to place is a mistake, not
//!   a no-op that silently ships a tree without its extensions.
//! - A candidate whose source is absent is reported as missing, never skipped.
//! - A `Force`-false candidate never overwrites a differing destination; the
//!   conflict is reported instead.
//!
//! ## Schema index
//!
//! `Place` declares the operation and its one relation, `Config`.

use std::path::Path;

use anyhow::{Context, Result};

use crate::Artifact::{Candidate, Fn as PlaceOne, Outcome};

/// Realise every candidate the config declares, in order.
pub fn Fn(Path:&Path) -> Result<()> {
	let Text = std::fs::read_to_string(Path)
		.with_context(|| format!("Cannot read artifact config: {}", Path.display()))?;

	let Declared = serde_json::from_str::<Vec<Candidate>>(&Text)
		.with_context(|| format!("Cannot parse artifact config: {}", Path.display()))?;

	if Declared.is_empty() {
		anyhow::bail!(
			"Artifact config declares no candidates: {}",
			Path.display()
		);
	}

	let mut Placed = 0usize;

	let mut Unchanged = 0usize;

	let mut Failed = 0usize;

	let mut Skipped = 0usize;

	for Each in &Declared {
		// Declared and withheld: reported, never placed, never a failure.
		if Each.Skip {
			Skipped += 1;

			println!("skipped	{}	{}", Each.From, Each.To);

			continue;
		}

		match PlaceOne(std::slice::from_ref(Each)) {
			Outcome::Published(One) => {
				Placed += 1;

				println!("published\t{}\t{}", One.From, One.To);
			},

			Outcome::Unchanged(One) => {
				Unchanged += 1;

				println!("unchanged\t{}\t{}", One.From, One.To);
			},

			Outcome::Conflict(One) => {
				Failed += 1;

				println!("conflict\t{}\t{}\t(Force=false)", One.From, One.To);
			},

			Outcome::Missing => {
				Failed += 1;

				println!("missing\t\t{}", Each.To);
			},

			Outcome::Refused(Why) => {
				Failed += 1;

				println!("refused\t\t{}\t{}", Each.To, Why);
			},
		}
	}

	println!(
		"\nArtifact: {} published, {} unchanged, {} skipped, {} failed",
		Placed, Unchanged, Skipped, Failed
	);

	match Failed == 0 {
		true => Ok(()),

		false => anyhow::bail!("{} artifact candidate(s) did not realise", Failed),
	}
}
