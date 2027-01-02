//! # Substitute::Contract::Registry::Witness: whether each contract's original module exists in a pinned source tree

/// Whether each contract's original module exists in a pinned source tree.
///
/// The contracts name modules by their **runtime** path. The pinned tree holds
/// TypeScript sources, so `vs/x/y.js` is looked for as `src/vs/x/y.ts` and then
/// as `src/vs/x/y.js`. A contract whose original module is absent is not
/// evidence about the current upstream revision, and retargeting it by basename
/// would be a guess.
pub fn Fn(EditorRoot: &std::path::Path) -> Vec<(String, bool)> {
	let mut Verdict: Vec<(String, bool)> = Vec::new();

	for Each in Registry() {
		let TypeScript = EditorRoot.join("src").join("vs").join(format!(
			"{}.ts",
			Each.OriginalModule
				.trim_start_matches("vs/")
				.trim_end_matches(".js")
		));

		let JavaScript = EditorRoot.join("src").join(&Each.OriginalModule);

		Verdict.push((
			Each.Identity.clone(),
			TypeScript.exists() || JavaScript.exists(),
		));
	}

	Verdict
}

use crate::Substitute::{Contract::Registry::Registry::Fn as Registry, Type};
