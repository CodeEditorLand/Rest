//! # Define::Fn: substitute matching reads with their literals, then fold

/// Substitute the matching imports, then fold the boolean branches.
///
/// Returns `None` when no rule owns the module.
///
/// # Errors
///
/// Returns the parse, semantic or patch diagnostics when substitution or
/// folding fails.
pub fn Fn(
	Text:&str,

	Path:&str,

	Rules:&[Rule],
) -> Result<Option<String>, Vec<String>> {
	if Rules.is_empty() {
		return Ok(None);
	}

	let Current = R!(Take_Some_Or(Substitute(Text, Path, Rules)?, Each, {
		return Ok(None);
	}));

	let Folded = Fold(&Current, Path)?;

	Ok(Some(Folded.unwrap_or(Current)))
}

use super::Folding::Fold::Fn as Fold;
use super::Rewriting::Substitute::Fn as Substitute;
use super::Rule::Struct as Rule;
