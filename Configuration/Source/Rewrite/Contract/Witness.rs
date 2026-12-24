//! # Rewrite::Contract::Witness

use crate::Rewrite::Contract::Placement::Struct as Placement;


/// The placement this product currently realises.
pub fn Fn() -> Placement {
	Placement {
		Application:"/Static/Application/",

		Extension:"/Extension/",

		FileScheme:"file:///",

		Scheme:"vscode-file://vscode-app/",
	}
}
