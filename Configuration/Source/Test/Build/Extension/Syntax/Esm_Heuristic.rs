//! # Test::Build::Extension::Syntax::Esm_Heuristic: the pre-AST line scan kept only as a malformed-input fallback
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: true when a trimmed line starts with `import `, `import{`, `import*`, `import.meta`, `export `, `export{` or `export*`.
//!
//! ## Limits
//!
//! - Fallback only for malformed input; comments and multiline forms are not understood.

/// The pre-AST line scan kept only as a malformed-input fallback.
pub(super) fn Fn(Text: &str) -> bool {
	for Line in Text.lines() {
		let Line = Line.trim_start_matches('\u{feff}').trim_start();

		if Line.starts_with("import ")
			|| Line.starts_with("import{")
			|| Line.starts_with("import*")
			|| Line.starts_with("import.meta")
			|| Line.starts_with("export ")
			|| Line.starts_with("export{")
			|| Line.starts_with("export*")
		{
			return true;
		}
	}

	false
}
