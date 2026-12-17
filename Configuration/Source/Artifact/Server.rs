//! # Artifact::Server: the tree the node server serves
//!
//! ## What this is
//!
//! The placements that turn the compiler's output into a runnable VS Code
//! server: the built-in extensions beside the code tree, the product and
//! package descriptors at the app root, and the entry that sets
//! `globalThis._VSCODE_FILE_ROOT` before anything loads. `Candidates` declares
//! them; this file realises them and decides the verdict.
//!
//! ## Why it exists
//!
//! The same four placements used to be a JSON file parsed by `Artifact::Place`,
//! which meant the build wrote a document so a build tool could read it back:
//! a serialisation round trip for a list that never leaves this crate. A
//! mutation is the house form - the declaration and the realisation sit
//! together, the paths are checked by the compiler, and a reader does not have
//! to hold two files in their head to know what the tree contains.
//!
//! The layout is upstream's `resources/app`: `out/` holds the code, so
//! `_VSCODE_FILE_ROOT` is `<root>/out`; `extensions/`, `product.json` and
//! `package.json` sit beside it, which is where the server's
//! `/oss-dev/static/out/` mount and its `../extensions` scan both look.
//!
//! ## What it refuses
//!
//! - A silent skip: any candidate that does not realise fails the run, so a
//!   build cannot finish with a half-placed tree.
//! - A second layout: every destination is derived in `Candidates` from the one
//!   `Layout`.
//!
//! ## Schema index
//!
//! `Server` declares the operation and its one child, `Candidates`.

pub mod Candidates;

use anyhow::Result;

use crate::{
	Artifact::{self, Outcome},
	Layout,
};

/// Realise the server tree's placements, in order.
pub fn Fn(Paths:&Layout::Struct) -> Result<()> {
	let List = Candidates::Fn(Paths);

	let mut Placed = 0usize;

	let mut Unchanged = 0usize;

	let mut Failed = 0usize;

	for Each in &List {
		match Artifact::Fn(std::slice::from_ref(Each)) {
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

				println!("conflict\t{}\t{}", One.From, One.To);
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
