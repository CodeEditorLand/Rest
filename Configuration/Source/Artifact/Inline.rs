//! # Artifact::Inline: a `data:text/javascript,` candidate written as a body
//!
//! ## What this is
//!
//! Writes an inline JavaScript body (the text after `data:text/javascript,`)
//! to the candidate's destination: `Unchanged` when the destination already
//! holds it, `Published` when written, `Refused` on an I/O failure.
//!
//! ## Why it exists
//!
//! One placement in the server tree - the `serve.js` entry that sets
//! `globalThis._VSCODE_FILE_ROOT` - has no source file to copy; the body lives
//! in the candidate. Keeping the inline case beside the copy case in the same
//! module family means a caller never has to know which kind a candidate is.
//!
//! ## What it refuses
//!
//! - A destination that differs and is not written: a non-NotFound read error
//!   is `Refused` with the cause.
//! - A missing parent directory: created before the write.

use super::{Candidate, DataPrefix, Outcome};

/// Write an inline body to the destination.
pub fn Fn(Each:&Candidate) -> Outcome {
	let Body = &Each.From[DataPrefix.len()..];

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

	let Result = Destination
		.parent()
		.map(|Parent| std::fs::create_dir_all(Parent))
		.unwrap_or(Ok(()))
		.and_then(|_| std::fs::write(Destination, Body));

	match Result {
		Ok(_) => Outcome::Published(Each.clone()),

		Err(Cause) => Outcome::Refused(Cause.to_string()),
	}
}
