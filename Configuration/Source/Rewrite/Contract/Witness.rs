//! # Rewrite::Contract::Witness: the placement this product currently realises

/// The placement this product currently realises.
pub fn Fn() -> Placement {
	Placement {
		Application: "/Static/Application/",

		Extension: "/Extension/",

		FileScheme: "file:///",

		Scheme: "vscode-file://vscode-app/",
	}
}

use crate::Rewrite::Contract::Placement::ContractPlacementRow as Placement;
