//! # Server::Staging::Swap: swap the staging tree into place, keeping the previous tree until the swap wins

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
pub fn Fn(Final: &str, Staging: &str, Previous: &str) -> anyhow::Result<()> {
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
						Hosted::BestEffort_Stderr!(
							"warn: previous tree {Previous} not removed: {Why}"
						);
					},
				}
			}

			Ok(())
		},

		Err(Why) => {
			let mut Rollback: Option<std::io::Error> = None;

			if Had {
				if let Err(Error) = std::fs::rename(Previous, Final) {
					Rollback = Some(Error);
				}
			}

			let Failure = anyhow::Error::new(Why)
				.context(format!("move {Staging} into {Final}"));

			Err(match Rollback {
				Some(Error) => {
					Failure.context(format!(
						"restoring previous {Previous} into {Final} failed: {Error}"
					))
				},

				None => Failure,
			})
		},
	}
}

use std::path::Path;

use anyhow::Context as _;
