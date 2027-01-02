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
pub fn Fn(Path: &Path) -> Result<()> {
	let Text = Hosted::File::Reads::Read::Fn(Path)
		.map_err(anyhow::Error::msg)
		.with_context(|| {
			format!("Cannot read artifact config: {}", Path.display())
		})?;

	let Declared = serde_json::from_str::<Vec<Candidate>>(&Text)
		.with_context(|| {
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

use crate::Artifact::{
	Model::{
		Candidate::ModelCandidateRow as Candidate,
		Outcome::ModelOutcomeEnum as Outcome,
	},
	Operation,
};

#[cfg(test)]
mod Tests {
	use super::Fn;

	#[test]
	fn place_streams_config_and_preserves_read_parse_and_empty_errors() {
		let Root = std::env::temp_dir()
			.join(format!("land-artifact-place-{}", std::process::id()));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("temp root");

		let Missing = Root.join("missing.json");

		let Read_Error = Fn(&Missing).expect_err("missing config refused");

		assert!(
			format!("{Read_Error:#}").contains("Cannot read artifact config"),
			"{Read_Error:#}"
		);

		let Malformed = Root.join("malformed.json");

		std::fs::write(&Malformed, b"{not json").expect("malformed write");

		let Parse_Error = Fn(&Malformed).expect_err("malformed config refused");

		assert!(
			format!("{Parse_Error:#}").contains("Cannot parse artifact config"),
			"{Parse_Error:#}"
		);

		let Empty = Root.join("empty.json");

		std::fs::write(&Empty, b"[]").expect("empty write");

		let Empty_Error = Fn(&Empty).expect_err("empty config refused");

		assert!(
			format!("{Empty_Error:#}").contains("declares no candidates"),
			"{Empty_Error:#}"
		);

		let _ = std::fs::remove_dir_all(&Root);
	}
}
