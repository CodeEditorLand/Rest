//! # Exclude::Pattern::Segment: one segment with `*` inside it
//!
//! ## Contract
//!
//! - `Fn(&str, &str) -> bool`: whether one segment matches one pattern segment,
//!   with `*` matching any run of characters.
//! - Delegates the wildcard match to `Hosted::Glob` (`Match::Fn` for the common
//!   case, `Match_Escaped::Fn` after quoting literal `?` and `\` when present),
//!   so Rest uses the shared cached linear-time matcher.
//!
//! ## Limits
//!
//! - Every character other than `*` is literal; `?` and `\` are not wildcard
//!   syntax in this data set.

/// Whether one segment matches one pattern segment, with `*` inside it.
pub(super) fn Fn(Name: &str, Pattern: &str) -> bool {
	if !Pattern.contains(['?', '\\']) {
		return Hosted::Glob::Match::Fn(Pattern, Name);
	}

	let mut Escaped = String::with_capacity(Pattern.len() + 2);

	for Character in Pattern.chars() {
		if matches!(Character, '?' | '\\') {
			Escaped.push('\\');
		}

		Escaped.push(Character);
	}

	Hosted::Glob::Match_Escaped::Fn(&Escaped, Name)
}
