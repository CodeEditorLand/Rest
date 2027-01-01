//! # Artifact::Copy::NeedsCopy: whether a destination needs the copy
//!
//! ## Contract
//!
//! - `Fn(&Path, &Path) -> bool`: whether the destination is absent, a different
//!   size, or older than the source; directories always need it.
//!
//! ## Limits
//!
//! - Freshness by size and time is a fast path, not proof of content identity.

/// Whether a destination needs the copy: absent, a different size, or older.
///
/// Directories always need it, so a walk descends into them.
pub fn Fn(Source: &Path, Destination: &Path) -> bool {

	let SourceStat =
		R!(Take_Ok_Or(std::fs::metadata(Source), Each, _, return true));

	match SourceStat.is_dir() {
		true => {
			return true;
		},

		false => {},
	}

	let DestinationStat =
		R!(Take_Ok_Or(std::fs::metadata(Destination), Each, _, return true));

	match DestinationStat.len() != SourceStat.len() {
		true => {
			return true;
		},

		false => {},
	}

	match (DestinationStat.modified(), SourceStat.modified()) {
		(Ok(Destination), Ok(Source)) => Destination < Source,

		_ => true,
	}
}

use std::path::Path;
