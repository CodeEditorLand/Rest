//! # Artifact::Inline: a `data:text/javascript,` candidate written as a body
//!
//! ## Contract
//!
//! - `Fn(&Candidate) -> Outcome`: writes the body after `data:text/javascript,`
//!   to the candidate's destination, returning `Unchanged` when the destination
//!   already holds it and `Published` when written.
//! - `MUST` create the destination's parent directory before writing.
//! - Refuses a non-`NotFound` read error or a write error with
//!   `Outcome::Refused` and the cause (mechanism: `Result` matched into
//!   `Outcome`).
//!
//! ## Limits
//!
//! - It trusts that `Candidate.From` starts with `DataPrefix`; slicing past the
//!   prefix on a non-inline candidate is not checked here.
//! - A differing destination is overwritten regardless of `Force`.

/// Write an inline body to the destination.
pub fn Fn(Each:&Candidate) -> Outcome {
	let Body = &Each.From[DataPrefix::Const.len()..];

	let Destination = std::path::Path::new(&Each.To);

	match std::fs::read_to_string(Destination) {
		Ok(Current) => {
			match Current == Body {
				true => {
					return Outcome::Unchanged(Each.clone());
				},

				false => {},
			}
		},

		Err(Cause) => {
			match Cause.kind() == std::io::ErrorKind::NotFound {
				true => {},

				false => {
					return Outcome::Refused(Cause.to_string());
				},
			}
		},
	}

	match Destination
		.parent()
		.map(|Parent| std::fs::create_dir_all(Parent))
		.unwrap_or(Ok(()))
		.and_then(|_| std::fs::write(Destination, Body))
	{
		Ok(_) => Outcome::Published(Each.clone()),

		Err(Cause) => Outcome::Refused(Cause.to_string()),
	}
}

use super::Model::Candidate::Struct as Candidate;
use super::Model::DataPrefix;
use super::Model::Outcome::Enum as Outcome;
