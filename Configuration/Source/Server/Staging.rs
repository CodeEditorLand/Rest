//! # Server::Staging: the swap lifecycle of the tree Rest hands on
//!
//! ## What this is
//!
//! The three operations that keep the served tree atomic: seed a staging
//! root, put a previous tree back after an interrupted swap, and swap a
//! finished staging tree into place.
//!
//! ## Why it exists
//!
//! The tree on disk is what the other Elements run. A build that writes in
//! place can be killed half-way and leave a tree that is neither the old one
//! nor the new one; rename is the only atomic operation the filesystem
//! offers, and these are the only three places it is used.
//!
//! ## What it refuses
//!
//! - A partial replace: a non-empty directory is never overwritten in one call,
//!   so the previous tree moves aside first and is removed only after the
//!   staging tree has taken its place.
//! - A lost tree: an interrupted swap is recovered by `Recover` at the start of
//!   the next build.

use std::path::Path;

use anyhow::Context as _;

/// Copy one tree to another, creating directories as it goes.
///
/// Used only to seed the staging root for an additive (`Clean=false`) build.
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
pub fn Swap(Final:&str, Staging:&str, Previous:&str) -> anyhow::Result<()> {
	if Path::new(Previous).exists() {
		std::fs::remove_dir_all(Previous).with_context(|| {
			format!("remove previous tree {Previous}")
		})?;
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
