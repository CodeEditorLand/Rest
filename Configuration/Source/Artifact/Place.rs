//! # Artifact::Place: realise a declared candidate set from a config file
//!
//! ## Contract
//!
//! - `Fn(&Path) -> Result<()>`: reads a JSON list of candidate objects, hands
//!   each one to `Artifact::Fn`, prints each outcome, and returns an error when
//!   any candidate did not realise.
//! - `MUST` refuse a config that declares no candidates.
//! - Refuses an unreadable or unparsable config, and a candidate reported as
//!   missing, conflicting or refused (mechanism: `anyhow::Result` with context
//!   and `anyhow::bail!`).
//!
//! ## Limits
//!
//! - It prints one line per candidate and a summary to stdout; the caller gets
//!   only success or failure.
//! - A `Force`-false candidate never overwrites a differing destination; the
//!   conflict is reported instead.
//!
//! Schema index: `Place` declares the operation and its one relation,
//! `Config`.

/// Realise every candidate the config declares, in order.
pub fn Fn(Path:&Path) -> Result<()> {
	let Text = std::fs::read_to_string(Path).with_context(|| {
		format!("Cannot read artifact config: {}", Path.display())
	})?;

	let Declared =
		serde_json::from_str::<Vec<Candidate>>(&Text).with_context(|| {
			format!("Cannot parse artifact config: {}", Path.display())
		})?;

	if Declared.is_empty() {
		anyhow::bail!(
			"Artifact config declares no candidates: {}",
			Path.display()
		);
	}

	let mut Placed = 0usize;

	let mut Unchanged = 0usize;

	let mut Failed = 0usize;

	for Each in &Declared {
		match Operation::Fn::Fn(std::slice::from_ref(Each)) {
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
		"\nArtifact: {} published, {} unchanged, {} failed",
		Placed, Unchanged, Failed
	);

	match Failed == 0 {
		true => Ok(()),

		false => {
			anyhow::bail!("{} artifact candidate(s) did not realise", Failed)
		},
	}
}

use std::path::Path;

use anyhow::{Context, Result};

use crate::Artifact::Model::Candidate::Struct as Candidate;
use crate::Artifact::Model::Outcome::Enum as Outcome;
use crate::Artifact::Operation;
