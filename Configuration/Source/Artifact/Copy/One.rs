//! # Artifact::Copy::One: copy one file
//!
//! ## Contract
//!
//! - `Fn(&Path, &Path, bool) -> Step`: copies one file, creating its parent
//!   directory; returns `Unchanged` when `NeedsCopy` is false and `Conflict`
//!   when the destination exists and `Force` is false.
//! - Refuses an I/O failure with `Step::Refused` and the cause (mechanism:
//!   `Result` matched into `Step`).
//!
//! ## Limits
//!
//! - Freshness by size and time (`NeedsCopy`) is a fast path, not proof of
//!   content identity.

/// Copy one file.
pub fn Fn(Source:&Path, Destination:&Path, Force:bool) -> Step {
	match Destination.parent() {
		Some(Parent) => {
			match std::fs::create_dir_all(Parent) {
				Ok(_) => {},

				Err(Cause) => {
					return Step::Refused(Cause.to_string());
				},
			}
		},

		None => {},
	}

	match NeedsCopy::Fn(Source, Destination) {
		false => {
			return Step::Unchanged;
		},

		true => {},
	}

	match !Force && Destination.exists() {
		true => {
			return Step::Conflict;
		},

		false => {},
	}

	match std::fs::copy(Source, Destination) {
		Ok(_) => Step::Published,

		Err(Cause) => Step::Refused(Cause.to_string()),
	}
}

use std::path::Path;

use super::NeedsCopy;
use super::Step::Enum as Step;
