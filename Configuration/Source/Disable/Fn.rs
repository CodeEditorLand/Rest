//! # Disable::Fn: decide one module's body from the selected subjects

/// Decide one module's body from the selected subjects.
pub fn Fn(Selections: &[Selection], Module: &str, Text: &str) -> Outcome {
	let Normalised = Spatial::Path::Slash::Fn(Module);

	match Selections.iter().any(|Each| {
		Normalised == Each.Module
			|| Normalised.ends_with(&format!("/{}", Each.Module))
	}) {
		false => {
			return Outcome::NotOwned;
		},

		true => {},
	}

	match Text.contains(Marker) {
		true => Outcome::AlreadyDisabled,

		false => Outcome::Disabled(Body.to_string()),
	}
}

use super::{
	Body::Const as Body,
	Marker::Const as Marker,
	Outcome::DisableOutcomeEnum as Outcome,
	Selection::DisableSelectionRow as Selection,
};
