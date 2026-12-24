//! # Artifact::Server::Fn: realise the server tree's placements, in order

use anyhow::Result;

use crate::Artifact::Model::Outcome::Enum as Outcome;
use crate::Artifact::Operation;
use crate::Layout;

use super::Candidate;

/// Realise the server tree's placements, in order.
pub fn Fn(Paths:&Layout::Struct) -> Result<()> {
	let List = Candidate::Fn::Fn(Paths);

	let mut Placed = 0usize;

	let mut Unchanged = 0usize;

	let mut Failed = 0usize;

	for Each in &List {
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
