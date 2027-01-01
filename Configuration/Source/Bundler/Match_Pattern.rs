//! # Bundler::Match_Pattern: match an external pattern against a module specifier
//!
//! ## Contract
//!
//! - `Fn(<Pattern>, <Specifier>) -> bool`: when the pattern contains `*`, the
//!   whole-specifier wildcard match is delegated to `Hosted::Glob::Match::Fn`
//!   (`*` any run, `?` one character). A pattern without `*` stays local
//!   package policy: it matches the specifier itself and its package subpaths
//!   (`vscode` matches `vscode/foo`).

/// Match an external pattern against a module specifier: `*` matches any run
/// of characters anywhere in the pattern; a pattern without `*` matches the
/// specifier itself and its package subpaths (`vscode` matches `vscode/foo`).
pub(super) fn Fn(Pattern: &str, Specifier: &str) -> bool {
	if Pattern.contains('*') {
		Hosted::Glob::Match::Fn(Pattern, Specifier)
	} else {
		Specifier == Pattern
			|| Specifier
				.strip_prefix(Pattern)
				.map(|Rest| Rest.starts_with('/'))
				.unwrap_or(false)
	}
}
