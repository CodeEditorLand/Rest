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
//!   content identity; the copy itself streams through
//!   `Hosted::File::Writes::CopyChanged` in bounded chunks and reports `Unchanged` when
//!   the bytes already match.

/// Copy one file.
pub fn Fn(Source: &Path, Destination: &Path, Force: bool) -> Step {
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

	match Hosted::File::Writes::CopyChanged::Fn(Source, Destination) {
		Ok(true) => Step::Published,

		Ok(false) => Step::Unchanged,

		Err(Cause) => Step::Refused(Cause.to_string()),
	}
}

#[cfg(test)]
mod Tests {
	use super::{Fn, Step};

	#[test]
	fn copy_streams_bytes_and_skips_identical_forced_copy() {
		let Root = std::env::temp_dir()
			.join(format!("land-artifact-copy-one-{}", std::process::id()));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("temp root");

		let Source = Root.join("source.bin");

		let Destination = Root.join("nested").join("dest.bin");

		let Bytes: Vec<u8> =
			(0..200_000usize).map(|Index| ((Index * 7) % 251) as u8).collect();

		std::fs::write(&Source, &Bytes).expect("write source");

		assert_eq!(Fn(&Source, &Destination, false), Step::Published);

		assert_eq!(std::fs::read(&Destination).expect("dest bytes"), Bytes);

		// Age the destination so the size/time fast path still asks for a copy;
		// identical bytes are proven by the bounded compare and left untouched.
		let Aged = std::time::SystemTime::UNIX_EPOCH
			+ std::time::Duration::from_secs(1_600_000_000);

		std::fs::File::options()
			.write(true)
			.open(&Destination)
			.expect("open destination")
			.set_modified(Aged)
			.expect("age destination");

		let Before =
			std::fs::metadata(&Destination).unwrap().modified().unwrap();

		assert_eq!(Fn(&Source, &Destination, true), Step::Unchanged);

		assert_eq!(
			std::fs::metadata(&Destination).unwrap().modified().unwrap(),
			Before,
			"identical bytes leave the destination untouched"
		);

		// A differing same-size source is published, and a non-forced differing
		// destination is a conflict.
		let mut Changed = Bytes.clone();

		Changed[100_000] ^= 0xFF;

		std::fs::write(&Source, &Changed).expect("write changed source");

		assert_eq!(Fn(&Source, &Destination, false), Step::Conflict);

		assert_eq!(Fn(&Source, &Destination, true), Step::Published);

		assert_eq!(std::fs::read(&Destination).expect("changed dest"), Changed);

		let _ = std::fs::remove_dir_all(&Root);
	}
}

use std::path::Path;

use super::{NeedsCopy, Step::CopyStepEnum as Step};
