//! # Server::Product::Disable_Row: one `Disable` Freeze row as a disable selection: `Target` is the module, `Key` the subject name and `Value` the JSON string `Capability` or `Contribution`

/// One `Disable` Freeze row as a disable selection: `Target` is the module,
/// `Key` the subject name and `Value` the JSON string `Capability` or
/// `Contribution` (the kind and name may be swapped).
pub(crate) fn Fn(
	Row: &Store::Build::Freeze::Type,
) -> Option<Disable::Selection::DisableSelectionRow> {
	let Kind = match Hosted::Boundary::Decode::Fn(
		&Row.Value,
		&Hosted::Boundary::Limit::Default(),
	) {
		Ok(serde_json::Value::String(Text)) => Text,

		_ => return None,
	};

	// The declared convention is `Key` = subject name and `Value` = subject
	// kind; also accept the two swapped, so a row that puts the kind in `Key`
	// still resolves.
	let Is_Kind = matches!(Kind.as_str(), "Capability" | "Contribution");

	let (Kind, Name) = match Is_Kind {
		true => (Kind, Row.Key.clone()),

		false => {
			match Row.Key.as_str() {
				"Capability" | "Contribution" => (Row.Key.clone(), Kind),

				_ => return None,
			}
		},
	};

	Some(Disable::Selection::DisableSelectionRow {
		Subject: match Kind.as_str() {
			"Capability" => {
				Disable::Subject::DisableSubjectEnum::Capability(Name)
			},

			"Contribution" => {
				Disable::Subject::DisableSubjectEnum::Contribution(Name)
			},

			_ => return None,
		},
		Module: Row.Target.clone(),
	})
}

use std::path::Path;

use crate::{
	Apply,
	Configure,
	Define,
	Disable,
	Realize,
	Rewrite,
	Sequential,
	Substitute,
};
