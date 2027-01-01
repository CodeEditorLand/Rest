//! # Define::Folding::Fold: fold constant-tested branches to a fixed point

/// Fold constant-tested branches and constant expressions to a fixed point.
pub(in crate::Define) fn Fn(
	Text: &str,

	Path: &str,
) -> Result<Option<String>, Vec<String>> {
	let mut Current = Text.to_string();

	let mut Changed = false;

	loop {
		match Fold_Once(&Current, Path)? {
			Some(Each) => {
				Current = Each;

				Changed = true;
			},

			None => {
				break;
			},
		}
	}

	match Changed {
		true => Ok(Some(Current)),

		false => Ok(None),
	}
}

use super::Fold_Once::Fn as Fold_Once;
