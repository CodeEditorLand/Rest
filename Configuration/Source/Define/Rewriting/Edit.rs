//! # Define::Rewriting::Edit: one validated edit over a span of Text

/// One validated edit over a span of `Text`: the expected bytes are read from
/// the text, so a drifted span is refused by `Patch::Fn::Fn` rather than
/// applied.
pub(in crate::Define) fn Fn(
	Text: &str,

	Start: usize,

	End: usize,

	Replacement: String,
) -> Patch::Edit::PatchEdit {
	Patch::Edit::PatchEdit {
		End,

		Expected: Text[Start..End].to_string(),

		Replacement,

		Start,
	}
}

use Syntactic::Text::Patch;
