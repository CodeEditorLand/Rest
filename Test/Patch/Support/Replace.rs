//! # Test::Patch::Support::Replace: a replacement edit

/// A replacement edit.
pub fn Fn(
	Start: usize,

	End: usize,

	Expected: &str,

	Replacement: &str,
) -> Patch::Edit::PatchEdit {
	Patch::Edit::PatchEdit {
		End,

		Expected: Expected.to_string(),

		Replacement: Replacement.to_string(),

		Start,
	}
}

use Syntactic::Text::Patch;
