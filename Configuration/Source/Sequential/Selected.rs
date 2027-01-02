//! # Sequential::Selected: replace the loader for the entry a selection names

/// Replace the loader for the entry a selection names, if it owns this module.
///
/// # Errors
///
/// Returns the parse diagnostics from `Fn` when the selected module fails to
/// parse.
pub fn Fn(
	Selections: &[Selection],

	Module: &str,

	Text: &str,

	Bundled: bool,
) -> Option<Result<Outcome, Vec<String>>> {
	let Normalised = Spatial::Path::Slash::Fn(Module);

	match Selections.iter().any(|Each| {
		Normalised == Each.Module
			|| Normalised.ends_with(&format!("/{}", Each.Module))
	}) {
		true => Some(Rewrite(Text, Bundled)),

		false => None,
	}
}

use super::{
	Fn::Fn as Rewrite,
	Outcome::SequentialOutcomeEnum as Outcome,
	Selection::SequentialSelectionRow as Selection,
};
