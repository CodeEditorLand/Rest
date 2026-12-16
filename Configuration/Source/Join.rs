//! # Join: two path parts as one path
//!
//! ## What this is
//!
//! `Join!(A, B)` answers the path `A` names, with `B` beneath it, as text.
//!
//! ## Why it exists
//!
//! Nineteen places composed a path by writing `format!("{}/{}", A, B)`. That is
//! string concatenation wearing a path's clothes: it cannot know that `A`
//! already ends with a separator, so `format!("{}/{}", "a/", "b")` is `a//b`,
//! and it cannot know that `B` is absolute, so it silently produces a path that
//! means something else. `Path::join` knows both.
//!
//! The composition is also a fact with more than one reader - the compile
//! output, the dependency scan, the asset carry, the strip root and the bundle
//! directory all name `Target` + `Out` - and nineteen copies of one rule is
//! nineteen chances to spell it differently.
//!
//! ## What it refuses
//!
//! - A separator guess: `MAIN_SEPARATOR` is never consulted here. The parts are
//!   joined as paths and rendered back to text, so the result is whatever
//!   `Path` produces, not a slash glued between two strings.
//! - A silent lossy path: `to_string_lossy` replaces an unpaired surrogate, and
//!   every part in this crate is a literal or a path that was already text, so
//!   the replacement cannot fire. A caller with bytes it must not lose passes a
//!   `Path` and stays out of this macro.
//! - A third part: two is the whole shape of every site. A longer chain is a
//!   composition with its own meaning and deserves its own address, not a
//!   variadic macro that hides it.

/// Two path parts as one path, as text.
#[macro_export]
macro_rules! Join {
	($Base:expr, $Below:expr $(,)?) => {{
		// `AsRef` on both parts, for the same reason `Read!` uses it: a caller
		// passes a literal, a `String` or a `&Path` and should not have to know
		// which reference depth the join wants.
		let BaseValue = $Base;

		let BelowValue = $Below;

		let Base:&::std::path::Path =
			::std::convert::AsRef::<::std::path::Path>::as_ref(&BaseValue);

		let Below:&::std::path::Path =
			::std::convert::AsRef::<::std::path::Path>::as_ref(&BelowValue);

		Base.join(Below).to_string_lossy().to_string()
	}};
}
