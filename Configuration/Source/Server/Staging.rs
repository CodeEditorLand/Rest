//! # Server::Staging: the swap lifecycle of the tree Rest hands on
//!
//! ## Contract
//!
//! - `Copy_Tree(&Path, &Path) -> anyhow::Result<()>`: copies one tree to
//!   another with `walkdir`, creating directories as it goes; used to seed the
//!   staging root for an additive (`Clean=false`) build.
//! - `Recover(<Final>, <Previous>) -> anyhow::Result<()>`: renames `Previous`
//!   back to `Final` when `Final` is absent and `Previous` exists, and is a
//!   no-op otherwise.
//! - `Swap(<Final>, <Staging>, <Previous>) -> anyhow::Result<()>`: moves
//!   `Final` aside, renames `Staging` into `Final`, and removes `Previous` only
//!   after the swap succeeds.
//! - `MUST` use rename as the only atomic step (mechanism: `std::fs::rename`).
//! - `MUST NOT` overwrite a non-empty directory in one call: the previous tree
//!   moves aside first (mechanism: the rename sequence in `Swap`).
//! - Refuses a failed copy, a failed removal of a stale `Previous`, or a failed
//!   rename as `Err`; after the swap succeeds, a `Previous` that cannot be
//!   removed is a printed warning, not an error (mechanism: `anyhow::Result`
//!   and the `Err` arm that prints).
//!
//! ## Limits
//!
//! - Does not verify that the staging tree is complete; a caller swaps only
//!   after its phases succeeded.
//! - A kill between the two renames in `Swap` leaves the tree under `Previous`
//!   until `Recover` runs at the start of the next build.
//! - `Copy_Tree` copies directories and regular files only; another entry type
//!   is skipped.
//!
//! Cohesive mechanism: `Copy_Tree`, `Recover` and `Swap` are the one swap
//! protocol - seeding, recovery and replacement share the same
//! `Final`/`Staging`/`Previous` names, and splitting them would let the three
//! disagree about the protocol.

use std::path::Path;

use anyhow::Context as _;

/// Copy one tree to another, creating directories as it goes.
///
/// Used only to seed the staging root for an additive (`Clean=false`) build.
///
/// # Errors
///
/// Returns an error when a walk entry cannot be read, or when a directory or
/// file cannot be created or copied.
pub fn Copy_Tree(From:&Path, To:&Path) -> anyhow::Result<()> {
	for Each in walkdir::WalkDir::new(From) {
		let Entry = Each?;

		let Relative = Entry.path().strip_prefix(From)?;

		let Target = To.join(Relative);

		if Entry.file_type().is_dir() {
			std::fs::create_dir_all(&Target)?;
		} else if Entry.file_type().is_file() {
			match Target.parent() {
				Some(Parent) => {
					std::fs::create_dir_all(Parent)?;
				},

				None => {},
			}

			std::fs::copy(Entry.path(), &Target)?;
		}
	}

	Ok(())
}

/// Put the previous tree back when a swap was interrupted between its two
/// renames.
///
/// A no-op when `Final` exists or `Previous` does not, so it is safe to call at
/// the start of every build.
///
/// # Errors
///
/// Returns an error when the rename fails.
pub fn Recover(Final:&str, Previous:&str) -> anyhow::Result<()> {
	if !Path::new(Final).exists() && Path::new(Previous).exists() {
		std::fs::rename(Previous, Final)?;
	}

	Ok(())
}

/// Swap the staging tree into place, keeping the previous tree until the swap
/// wins.
///
/// Rename is the only atomic operation the filesystem offers, and a non-empty
/// directory cannot be replaced in one call: the previous tree moves aside, the
/// staging tree takes its place, and the previous tree is removed only after
/// that succeeds. A kill between the two renames is recovered at the start of
/// the next build (see `Recover`).
///
/// # Errors
///
/// Returns an error when a stale `Previous` cannot be removed, `Final` cannot
/// be moved aside, or `Staging` cannot be renamed into `Final`. When the last
/// rename fails and `Final` was moved aside, it is renamed back.
pub fn Swap(Final:&str, Staging:&str, Previous:&str) -> anyhow::Result<()> {
	if Path::new(Previous).exists() {
		std::fs::remove_dir_all(Previous)
			.with_context(|| format!("remove previous tree {Previous}"))?;
	}

	let Had = Path::new(Final).exists();

	if Had {
		std::fs::rename(Final, Previous)
			.with_context(|| format!("move {Final} aside to {Previous}"))?;
	}

	match std::fs::rename(Staging, Final) {
		Ok(()) => {
			if Had {
				// The swap already succeeded; a previous tree that cannot be
				// removed is a warning, not a failed build - the next run's
				// `Recover`/`Swap` clears it.
				match std::fs::remove_dir_all(Previous) {
					Ok(()) => {},

					Err(Why) => {
						eprintln!(
							"warn: previous tree {Previous} not removed: {Why}"
						);
					},
				}
			}

			Ok(())
		},

		Err(Why) => {
			if Had {
				let _ = std::fs::rename(Previous, Final);
			}

			Err(anyhow::Error::new(Why))
				.with_context(|| format!("move {Staging} into {Final}"))
		},
	}
}
