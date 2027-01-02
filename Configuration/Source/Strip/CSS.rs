//! # Strip::CSS: rewrite every side-effect CSS import into a runtime loader call

/// Rewrite every side-effect CSS import into a runtime loader call.
///
/// Returns `None` when the module has no such import.
///
/// # Errors
///
/// Returns the parser diagnostics when the text does not parse and the edit
/// refusal when the shared validated patch engine refuses the rewrite.
pub fn Fn(Text: &str, FilePath: &str) -> Result<Option<String>, Vec<String>> {
	super::CSS_Import::Fn(Text, FilePath, &|Source| {
		let Literal = Syntactic::TypeScript::Emit::String::Fn(Source);

		Ok(Loader_Program.trim_end().replace("__LAND_SOURCE__", &Literal))
	})
}

use crate::Strip::Loader_Program::Const as Loader_Program;
