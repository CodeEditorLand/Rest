//! # NLS::Replace::Format::Pseudo: the `_format` pseudo-localization arm
//!
//! ## Contract
//!
//! - `Fn(Message: &str) -> String`: the result `vs/nls`'s `_format` returns
//!   when the active language is `pseudo` (or the page hash carries
//!   `pseudo=true`): every lowercase vowel `a`, `o`, `u`, `e`, `i` is doubled
//!   and the result is wrapped in the fullwidth brackets U+FF3B `［` and U+FF3D
//!   `］`.
//!
//! ## Limits
//!
//! - It is the text transform only: the caller decides whether the runtime
//!   language is pseudo. Build-time inlining does not emit the runtime language
//!   check, so a build that replaces `localize` with a literal still does not
//!   pseudo-localize that literal at run time.
//! - Only ASCII lowercase vowels are doubled; uppercase vowels, other letters,
//!   digits, punctuation and placeholders are copied verbatim.

/// Apply `_format`'s pseudo-localization transform to one formatted message.
pub fn Fn(Message:&str) -> String {
	let mut Out = String::with_capacity(Message.len() + 2);

	Out.push('\u{FF3B}');

	for Each in Message.chars() {
		Out.push(Each);

		if matches!(Each, 'a' | 'o' | 'u' | 'e' | 'i') {
			Out.push(Each);
		}
	}

	Out.push('\u{FF3D}');

	Out
}

#[cfg(test)]
mod Tests {
	use super::Fn;

	/// The transform matches `"［" + result.replace(/[aouei]/g, "$&$&") + "］"`
	/// from the compiled `vs/nls.js`.
	#[test]
	fn doubles_lowercase_vowels_and_wraps_in_fullwidth_brackets() {
		assert_eq!(Fn("Hello World"), "［Heelloo Wooorld］");

		assert_eq!(Fn("Open File"), "［Oopeen Fiilee］");

		assert_eq!(Fn("aouei"), "［aaoouueeii］");
	}

	/// Uppercase vowels, digits, punctuation and placeholders are unchanged
	/// apart from the wrapping brackets.
	#[test]
	fn leaves_non_vowel_text_verbatim() {
		assert_eq!(Fn("AEIOU"), "［AEIOU］");

		assert_eq!(Fn("Save {0}?"), "［Saavee {0}?］");

		assert_eq!(Fn(""), "［］");

		assert_eq!(Fn("éà"), "［éà］");
	}
}
